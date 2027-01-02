//! **A spline wall standing on a plane at one point**: the certificate
//! the point-touch door (`topo`'s `boolean/point_touch.rs`) and the
//! at-rest census read of a pair whose touch has no closed form.
//!
//! The wall's height over the plane, `H = n·(S − o)` with `n` the plane's
//! outward normal, is one rational function of the chart. Read in
//! certification arithmetic, off its own Bernstein net, so that the
//! wall's other two coordinates never enter:
//!
//! 1. **Where the wall comes near.** The chart is halved, and a cell
//!    whose height stays over `m` is dropped (`m` twice the band's
//!    escalation threshold, [`near_height`]). What is kept lies in one
//!    rectangle `W`; the rest of the chart clears the plane by `m`. A
//!    chart point under `−m` ends the walk: the wall crosses.
//! 2. **That it comes near once.** `H`'s Hessian is enclosed over `W`,
//!    and where it is positive definite there `H` is strictly convex on
//!    `W`: one lowest point, and no saddle. The sign is the enclosure's
//!    own, which holds its rounding, so a wall however slightly bulged
//!    is read as bulged. A knot line the chart is `C¹` across keeps the
//!    gradient, and so the convexity; across a crease nothing is read.
//! 3. **Where.** The lowest point by Newton on `H`, taken where the
//!    gradient left over holds it within the height's own rounding of the
//!    least, or within a millionth of `m`.
//! 4. **How far the near arc runs.** With `λ` the Hessian's least
//!    eigenvalue over `W` in lengths along the wall, `H ≤ m` holds only
//!    within `(g + √(g² + 2λ(m − H)))/λ` of the point, enclosed outward.
//!    That is all of the wall within `m` of the plane, and a reader that
//!    takes the touch as a point has to place this whole disc
//!    ([`WallTouch::arc`]).
//!
//! [`wall_near`] is the first step alone, for a reader that asks only which
//! part of the wall comes near: it reads a wall that leaves the plane at a
//! slope from its own border, which the steps after it do not.
//!
//! What [`wall_touch`] does not read is `None`, never a touch: a wall that crosses, a
//! saddle (a round waist at its neck against an upright plane is one), a
//! line of contact or a flat patch, a touch on a crease or on a closed
//! chart's seam, and a walk that spends [`CELLS`]. The pair then goes to
//! the stage that meets it, which refuses it on its own reading: the cap
//! picks a route and decides nothing.

use geom::{NurbsSurface, bracket_mid as middle};
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Band, Bounds as _, Interval, Point3, Real, SpanLocate, Vec3};

/// **How near two carriers count as near one another about a touch**, in
/// metres: twice the band's escalation threshold, so that past it a gap is
/// definite with the band to spare. The one length the point-touch door
/// and this certificate size their near parts by.
#[must_use]
pub fn near_height(band: Band) -> f64 {
    near_width(band).get()
}

/// [`near_height`] as the width a scalar enters it by.
#[must_use]
pub fn near_width(band: Band) -> geom_core::BandWidth {
    band.escalate_width().times(geom_core::lit!(2.0))
}

/// The most cells a walk reads past the chart's own knot cells. A touch
/// takes a few dozen at every ε the kernel admits, a hundred where one bend
/// is a hundredth of the other; a line of contact doubles its cells every
/// other round and spends any cap.
// work-bound: construction — spent, the certificate reads no touch, and the pair goes to the stage
// that reads any other pair
const CELLS: usize = 512;

/// The near cells past which [`wall_near`] halves them no further all at
/// once.
// work-bound: construction — a coarser walk gives a wider ball that holds the near part as well
const NEAR_CELLS: usize = 64;

/// The centers [`wall_near`] tries.
// work-bound: construction — the first center's ball holds the near part as well
const CENTERS: usize = 3;

/// The rounds [`wall_near`] cuts the farthest cells in about one center.
// work-bound: construction — fewer rounds give a wider ball that holds the near part as well
const FAR_ROUNDS: usize = 6;

/// The farthest cells that each of [`FAR_ROUNDS`] cuts.
// work-bound: construction — as [`FAR_ROUNDS`]
const FAR_CELLS: usize = 32;

/// How far under the reported point the wall may still reach, as a part of
/// `m`, where the height's own rounding is less: a millionth, which no
/// reading of the gap against the band can tell. The rounding alone would
/// refuse a height that happens to be read exactly.
const SLIGHT: f64 = 1e-6;

/// The most Newton steps to the lowest point.
// work-bound: construction — spent, the point reached is read as any other proposal is: by how far
// under it the wall may still reach
const STEPS: usize = 32;

/// A wall's one near arc on a plane, and its lowest point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallTouch {
    /// The lowest point's chart parameters: the wall is nowhere lower
    /// than there, to the height's rounding or a millionth of `m`.
    pub at: (f64, f64),
    /// How far the near arc runs from the point, in metres and from above:
    /// all of the wall within `m` of the plane, `m` included. Outside a
    /// ball of this radius neither face has a point within the band of the
    /// other's carrier.
    pub arc: f64,
}

/// **A ball that holds the near part of a wall** ([`wall_near`]): it says
/// nothing of a touch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NearBall {
    /// The chart parameters of its center, a point of the wall.
    pub at: (f64, f64),
    /// Its radius, in metres and from above.
    pub radius: f64,
}

/// The number `x`, held exactly.
fn at_point(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// A rectangle of the chart.
type Rect = ((f64, f64), (f64, f64));

/// The orders of a jet, `(along u, along v)`, in the order [`Cell`] keeps.
const ORDERS: [(usize, usize); 6] = [(0, 0), (1, 0), (0, 1), (2, 0), (1, 1), (0, 2)];

/// A Bernstein net, row-major in `u`.
struct Net {
    /// The `v` coefficient count.
    nv: usize,
    at: Vec<Interval>,
}

/// A direction of a cell: its span, and the Bézier knots of each degree a
/// net or its partials have along it, by degree.
struct Axis {
    ends: (f64, f64),
    knots: Vec<Option<KnotVector>>,
}

impl Axis {
    fn of(degree: usize, ends: (f64, f64)) -> Self {
        let knots = (0..=degree).map(|p| KnotVector::bezier(p, ends).ok());
        Self {
            ends,
            knots: knots.collect(),
        }
    }

    /// The Bernstein row `row` over this span, restricted to `part`.
    fn restrict(&self, row: Vec<Interval>, part: (f64, f64)) -> Option<Vec<Interval>> {
        let degree = row.len() - 1;
        if degree == 0 || part == self.ends {
            return Some(row);
        }
        let knots = self.knots[degree].as_ref()?;
        let ends = (at_point(part.0), at_point(part.1));
        let span = knots.span(degree)?;
        span.with_window(&row)?.restrict(ends).ok()
    }

    /// The Bernstein row of `row`'s derivative.
    fn slope(&self, row: &[Interval]) -> Vec<Interval> {
        let degree = row.len() - 1;
        if degree == 0 {
            return vec![at_point(0.0)];
        }
        #[allow(clippy::cast_precision_loss)]
        let rate = at_point(degree as f64) / (at_point(self.ends.1) - at_point(self.ends.0));
        row.windows(2).map(|w| (w[1] - w[0]) * rate).collect()
    }
}

impl Net {
    /// The net with `f` applied to each of its lines along `u`, or `v`.
    fn lines(
        &self,
        along_u: bool,
        f: impl Fn(Vec<Interval>) -> Option<Vec<Interval>>,
    ) -> Option<Self> {
        let nu = self.at.len() / self.nv;
        if along_u {
            let columns = (0..self.nv)
                .map(|j| f((0..nu).map(|i| self.at[i * self.nv + j]).collect()))
                .collect::<Option<Vec<_>>>()?;
            let rows = columns.first()?.len();
            let at = (0..rows).flat_map(|i| columns.iter().map(move |c| c[i]));
            return Some(Self {
                nv: self.nv,
                at: at.collect(),
            });
        }
        let rows = (0..nu)
            .map(|i| f(self.at[i * self.nv..(i + 1) * self.nv].to_vec()))
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            nv: rows.first()?.len(),
            at: rows.concat(),
        })
    }

    fn restrict(&self, (u, v): (&Axis, &Axis), part: Rect) -> Option<Self> {
        self.lines(true, |row| u.restrict(row, part.0))?
            .lines(false, |row| v.restrict(row, part.1))
    }

    /// The hull of the net's coefficients: an enclosure of its form.
    fn hull(&self) -> Option<Interval> {
        self.at.iter().copied().reduce(Interval::enclosure_hull)
    }
}

/// One knot cell of the wall: the homogeneous height `w·H` and the weight
/// `w`, each with its partials in [`ORDERS`]' order, over the whole span.
struct Cell {
    u: Axis,
    v: Axis,
    height: Vec<Net>,
    weight: Vec<Net>,
}

/// A net's partials, in [`ORDERS`]' order.
fn partials(net: &Net, u: &Axis, v: &Axis) -> Option<Vec<Net>> {
    ORDERS
        .iter()
        .map(|&(du, dv)| {
            let mut out = net.lines(true, Some)?;
            for _ in 0..du {
                out = out.lines(true, |row| Some(u.slope(&row)))?;
            }
            for _ in 0..dv {
                out = out.lines(false, |row| Some(v.slope(&row)))?;
            }
            Some(out)
        })
        .collect()
}

/// `H`'s jet over a rectangle: `H, H_u, H_v, H_uu, H_uv, H_vv`.
type Jet = [Interval; 6];

impl Cell {
    fn rect(&self) -> Rect {
        (self.u.ends, self.v.ends)
    }

    /// Whether `part` may hold a point of the wall no higher than `m`: one
    /// of its coefficients is not certified above it. A coefficient that no
    /// bracket holds is not. And whether the wall is through the plane at
    /// a corner of `part`, lower than `-m`, where a Bernstein net is the
    /// function.
    fn near(&self, part: Rect, m: f64) -> Option<(bool, bool)> {
        let axes = (&self.u, &self.v);
        let (h, w) = (
            self.height[0].restrict(axes, part)?,
            self.weight[0].restrict(axes, part)?,
        );
        let ratio = |k: usize| h.at[k] / w.at[k];
        let last = h.at.len() - 1;
        let mut corners = [0, h.nv - 1, last + 1 - h.nv, last].into_iter();
        Some((
            !(0..=last).all(|k| certified_lo(ratio(k)) > m),
            corners.any(|k| certified_hi(ratio(k)) < -m),
        ))
    }

    /// `H`'s jet over `part`, by the quotient rule over the partials'
    /// hulls.
    fn jet(&self, part: Rect) -> Option<Jet> {
        let axes = (&self.u, &self.v);
        let read = |nets: &[Net]| -> Option<Vec<Interval>> {
            nets.iter()
                .map(|n| n.restrict(axes, part)?.hull())
                .collect()
        };
        let (n, w) = (read(&self.height)?, read(&self.weight)?);
        let two = at_point(2.0);
        let h = n[0] / w[0];
        let hu = (n[1] - h * w[1]) / w[0];
        let hv = (n[2] - h * w[2]) / w[0];
        Some([
            h,
            hu,
            hv,
            (n[3] - two * hu * w[1] - h * w[3]) / w[0],
            (n[4] - hu * w[2] - hv * w[1] - h * w[4]) / w[0],
            (n[5] - two * hv * w[2] - h * w[5]) / w[0],
        ])
    }
}

/// The wall's height over the plane, cell by cell.
struct Height {
    cells: Vec<Cell>,
    /// The parameters of the creases, along `u` and along `v`: the knots
    /// the chart is no more than continuous across.
    creases: (Vec<f64>, Vec<f64>),
}

/// A direction's nonempty spans, with their ends, and its creases; none
/// where a knot is no point.
#[allow(clippy::type_complexity)]
fn spans(knots: &Knots<Interval>) -> Option<(Vec<(usize, (f64, f64))>, Vec<f64>)> {
    let kinds = knots.structure();
    let point = |i: usize| knots.values()[i].ends()?.point();
    let mut out: Vec<(usize, (f64, f64))> = Vec::new();
    let mut creases = Vec::new();
    for i in kinds.first_span()..=kinds.last_span() {
        if !kinds.span_is_nonempty(i) {
            continue;
        }
        let ends = (point(i)?, point(i + 1)?);
        // The knots between two nonempty spans are one run.
        if let Some(&(before, _)) = out.last()
            && i - before >= knots.degree()
        {
            creases.push(ends.0);
        }
        out.push((i, ends));
    }
    Some((out, creases))
}

impl Height {
    fn of(
        wall: &NurbsSurface<Interval>,
        origin: Point3<Interval>,
        outward: Vec3<Interval>,
    ) -> Option<Self> {
        let (ku, kv) = (wall.knot_values_u(), wall.knot_values_v());
        let ((us, cu), (vs, cv)) = (spans(ku)?, spans(kv)?);
        let mut cells = Vec::with_capacity(us.len() * vs.len());
        for &(iu, eu) in &us {
            for &(iv, ev) in &vs {
                let win = wall.window(iu, iv)?;
                let (u, v) = (Axis::of(ku.degree(), eu), Axis::of(kv.degree(), ev));
                let bezier = |f: &dyn Fn(usize) -> Interval| {
                    let window = Net {
                        nv: kv.degree() + 1,
                        at: (0..=ku.degree())
                            .flat_map(|i| (0..=kv.degree()).map(move |j| (i, j)))
                            .map(|(i, j)| f(win.row(i) + j))
                            .collect(),
                    };
                    window
                        .lines(true, |row| {
                            let row = win.span_u().with_window(&row)?;
                            row.restrict((at_point(eu.0), at_point(eu.1))).ok()
                        })?
                        .lines(false, |row| {
                            let row = win.span_v().with_window(&row)?;
                            row.restrict((at_point(ev.0), at_point(ev.1))).ok()
                        })
                };
                let height =
                    bezier(&|k| wall.held_weights()[k] * outward.dot(wall.control()[k] - origin))?;
                let weight = bezier(&|k| wall.held_weights()[k])?;
                let (height, weight) = (partials(&height, &u, &v)?, partials(&weight, &u, &v)?);
                cells.push(Cell {
                    u,
                    v,
                    height,
                    weight,
                });
            }
        }
        Some(Self {
            cells,
            creases: (cu, cv),
        })
    }

    /// Every knot cell, whole.
    fn whole(&self) -> Vec<(usize, Rect)> {
        let cells = self.cells.iter().enumerate();
        cells.map(|(k, cell)| (k, cell.rect())).collect()
    }

    /// `H`'s jet over `part`, over every knot cell it has a stretch of;
    /// none where a crease runs inside it.
    fn jet(&self, part: Rect) -> Option<Jet> {
        let inside = |at: &[f64], (a, b): (f64, f64)| at.iter().any(|&x| a < x && x < b);
        if inside(&self.creases.0, part.0) || inside(&self.creases.1, part.1) {
            return None;
        }
        let meet = |(a0, a1): (f64, f64), (b0, b1): (f64, f64)| {
            let (lo, hi) = (a0.max(b0), a1.min(b1));
            // A part of no width meets the cells its point is in.
            (lo < hi || (lo == hi && b0 == b1)).then_some((lo, hi))
        };
        let mut out: Option<Jet> = None;
        for cell in &self.cells {
            let (Some(u), Some(v)) = (meet(cell.u.ends, part.0), meet(cell.v.ends, part.1)) else {
                continue;
            };
            let read = cell.jet((u, v))?;
            out = Some(out.map_or(read, |held| {
                core::array::from_fn(|k| held[k].enclosure_hull(read[k]))
            }));
        }
        out
    }
}

/// `x`'s greatest size, from above.
fn size(x: Interval) -> f64 {
    certified_hi(x).max(-certified_lo(x))
}

/// The greater eigenvalue of the symmetric form `a, b, c`.
fn greater(a: Interval, b: Interval, c: Interval) -> Interval {
    let two = at_point(2.0);
    (a + c + ((a - c).powi(2) + (two * b).powi(2)).sqrt()) / two
}

/// `H`'s convexity on a rectangle: the least eigenvalue of
/// its Hessian in lengths along the wall, from below, `scale` metres to
/// each parameter; none where it is not certified positive.
fn bend(jet: &Jet, scale: (f64, f64)) -> Option<f64> {
    let (su, sv) = (at_point(scale.0), at_point(scale.1));
    let (a, b, c) = (jet[3] / su.powi(2), jet[4] / (su * sv), jet[5] / sv.powi(2));
    let determinant = a * c - b.powi(2);
    // The lesser eigenvalue is the determinant over the greater.
    let least = certified_lo(determinant / greater(a, b, c));
    (certified_lo(a) > 0.0 && certified_lo(c) > 0.0 && least > 0.0).then_some(least)
}

/// The wall's speeds along `u` and `v` at the middle of `part`, in metres
/// to a parameter: a scale to read lengths along the wall in, any positive
/// pair of which is sound.
fn speeds(wall: &NurbsSurface<Interval>, part: Rect) -> (f64, f64) {
    let jet = wall.point_ders(middle(part.0), middle(part.1));
    let speed = |d: Vec3<Interval>| d.norm().middle().unwrap_or(f64::NAN);
    (speed(jet.du), speed(jet.dv))
}

/// The most the chart stretches a length read at `scale`, over `part`: the
/// greater singular value of its first partials, from above. They are read
/// along `outward` and two directions square to it, one of them the way
/// `along` runs, so the reading is the wall's however it is turned: over a
/// near arc the partials turn by little and first toward `outward`, which
/// adds to their length at second order alone.
fn stretch(
    wall: &NurbsSurface<Interval>,
    part: Rect,
    scale: (f64, f64),
    (along, outward): (Vec3<Interval>, Vec3<Interval>),
) -> Option<Interval> {
    let e = outward.cross(along);
    let e = e * (at_point(1.0) / e.norm());
    let axes = (e.cross(outward), e, outward);
    let turned = wall.map_points(|p| {
        let p = p - Point3::origin();
        Point3::new(p.dot(axes.0), p.dot(axes.1), p.dot(axes.2))
    });
    let (su, sv, _) = turned.rect_jet(part.0, part.1)?;
    let (u, v) = (at_point(scale.0), at_point(scale.1));
    let (a, b, c) = (
        su.norm_squared() / u.powi(2),
        su.dot(sv) / (u * v),
        sv.norm_squared() / v.powi(2),
    );
    Some(greater(a, b, c).sqrt())
}

/// Each cell cut across its longer way at `scale`; none where a cell has
/// no width left to cut, or the chart no speed.
fn halved(cells: Vec<(usize, Rect)>, scale: (f64, f64)) -> Option<Vec<(usize, Rect)>> {
    let mut out = Vec::with_capacity(2 * cells.len());
    for (k, (u, v)) in cells {
        let (um, vm) = (middle(u), middle(v));
        let cut = if (u.1 - u.0) * scale.0 >= (v.1 - v.0) * scale.1 {
            (u.0 < um && um < u.1).then_some([((u.0, um), v), ((um, u.1), v)])
        } else {
            (v.0 < vm && vm < v.1).then_some([(u, (v.0, vm)), (u, (vm, v.1))])
        };
        out.extend(cut?.map(|part| (k, part)));
    }
    Some(out)
}

/// Newton on `H` from the middle of `w`, kept inside it: a proposal, whose
/// gradient the caller reads.
fn lowest(height: &Height, w: Rect) -> Option<(f64, f64)> {
    let mut at = (middle(w.0), middle(w.1));
    for _ in 0..STEPS {
        let jet = height.jet(((at.0, at.0), (at.1, at.1)))?;
        let [_, gu, gv, a, b, c] = jet.map(|x| x.middle().unwrap_or(f64::NAN));
        let determinant = a * c - b.powi(2);
        let step = (
            (c * gu - b * gv) / determinant,
            (a * gv - b * gu) / determinant,
        );
        let next = (
            (at.0 - step.0).max(w.0.0).min(w.0.1),
            (at.1 - step.1).max(w.1.0).min(w.1.1),
        );
        if !(next.0.is_finite() && next.1.is_finite()) {
            return None;
        }
        if next == at {
            break;
        }
        at = next;
    }
    Some(at)
}

/// **Whether `wall` stands clear of a plane all over**: all of its height
/// over the plane through `origin` with unit normal `normal` lies past `m`
/// ([`near_height`]), on one side or the other, by the walk the touch is found
/// by. So the two have no point within the band of each other. `false` says
/// nothing: the wall may cross, touch, or stand so near along so long a stretch
/// that the walk spends [`CELLS`], and the pair goes to the reading that it
/// would have had.
pub(crate) fn stands_clear(
    wall: &NurbsSurface<Interval>,
    origin: Point3<Interval>,
    normal: Vec3<Interval>,
    band: Band,
) -> bool {
    let clear = |outward: Vec3<Interval>| {
        Height::of(wall, origin, outward)
            .and_then(|height| near_part(wall, &height, near_height(band), |_, _| None::<()>))
            .is_some_and(|near| near.is_none())
    };
    clear(normal) || clear(-normal)
}

/// A wall's part near its plane ([`near_part`]): the rectangle that holds it,
/// the wall's speeds there, and what was settled of it.
type NearPart<R> = (Rect, (f64, f64), R);

/// **The part of `wall` whose height may be within `m` of zero**, cut finer
/// until `settles` answers of its rectangle and speeds. `Some(None)` where no part may be, the wall then
/// standing past `m` all over; `None` where it passes through, or the walk
/// spends [`CELLS`].
fn near_part<R>(
    wall: &NurbsSurface<Interval>,
    height: &Height,
    m: f64,
    settles: impl Fn(Rect, (f64, f64)) -> Option<R>,
) -> Option<Option<NearPart<R>>> {
    let (mut near, mut read) = (height.whole(), 0);
    loop {
        let mut kept = Vec::new();
        for (k, part) in near {
            let (is_near, through) = height.cells[k].near(part, m)?;
            if through {
                // Such a wall is refused at its lowest point in any case:
                // stopping here saves a crossing pair the walk, a hundred
                // times what it costs otherwise.
                return None;
            }
            if is_near {
                kept.push((k, part));
            }
        }
        let Some(w) = kept.iter().map(|&(_, part)| part).reduce(|a, b| {
            let hull = |a: (f64, f64), b: (f64, f64)| (a.0.min(b.0), a.1.max(b.1));
            (hull(a.0, b.0), hull(a.1, b.1))
        }) else {
            return Some(None);
        };
        let scale = speeds(wall, w);
        if let Some(settled) = settles(w, scale) {
            return Some(Some((w, scale, settled)));
        }
        near = halved(kept, scale)?;
        read += near.len();
        if read > CELLS {
            return None;
        }
    }
}

/// **The one point `wall` stands on the plane at** (module docs), the
/// plane through `origin` with outward unit normal `outward`, and
/// `same_sense` the wall's face's sense against its chart normal. The
/// wall's own outward side faces the plane there, so its material stands
/// off it. That the lowest point is *on* the plane is the caller's to
/// decide, at its own scalar, of [`WallTouch::at`]; one further than `m`
/// from the plane, either way, is `None`.
#[must_use]
// The negated comparisons refuse a NaN.
#[allow(clippy::neg_cmp_op_on_partial_ord)]
pub fn wall_touch(
    (wall, same_sense): (&NurbsSurface<Interval>, bool),
    origin: Point3<Interval>,
    outward: Vec3<Interval>,
    band: Band,
) -> Option<WallTouch> {
    let m = near_height(band);
    let height = Height::of(wall, origin, outward)?;
    let (w, scale, least) = near_part(wall, &height, m, |w, scale| {
        height.jet(w).and_then(|jet| bend(&jet, scale))
    })??;
    let at = lowest(&height, w)?;
    let jet = height.jet(((at.0, at.0), (at.1, at.1)))?;
    let slope =
        ((jet[1] / at_point(scale.0)).powi(2) + (jet[2] / at_point(scale.1)).powi(2)).sqrt();
    let g = at_point(size(slope));
    // A strictly convex height falls no further below a point than its
    // slope there allows.
    let dip = certified_hi(g.powi(2) / (at_point(2.0) * at_point(least)));
    let rounding = certified_hi(jet[0]) - certified_lo(jet[0]);
    if !(dip <= rounding.max(m * SLIGHT)) {
        return None;
    }
    if certified_lo(jet[0]) > m || certified_hi(jet[0]) < -m {
        return None;
    }
    let over = at_point((m - certified_lo(jet[0])).max(0.0));
    // The near arc, in lengths along the wall, from a bend `H` keeps over
    // it. The first bend is read over all of `W`; the arc it gives holds
    // every near point, so the bend is read again over that arc alone,
    // while that shortens it by more than a millionth: what is left is the
    // wall's, and little of it where the walk happened to stop.
    let within = |bent: f64| {
        let bent = at_point(bent);
        certified_hi((g + (g.powi(2) + at_point(2.0) * bent * over).sqrt()) / bent)
    };
    let mut held = (w, within(least));
    loop {
        let about = |c: f64, scale: f64, (lo, hi): (f64, f64)| {
            let half = certified_hi(at_point(held.1) / at_point(scale));
            ((c - half).next_down().max(lo), (c + half).next_up().min(hi))
        };
        let part = (
            about(at.0, scale.0, held.0.0),
            about(at.1, scale.1, held.0.1),
        );
        let Some(run) = height
            .jet(part)
            .and_then(|jet| bend(&jet, scale))
            .map(within)
        else {
            break;
        };
        let shorter = run < (1.0 - 1e-6) * held.1;
        held = (part, run.min(held.1));
        if !shorter {
            break;
        }
    }
    let (w, run) = held;
    let ders = wall.point_ders(at.0, at.1);
    let stretch = stretch(wall, w, scale, (ders.du, outward))?;
    // A point of the plane within `m` of the wall is that much further off.
    let arc = certified_hi(at_point(run) * stretch + at_point(m));
    // The wall's outward side at the point, against the plane's.
    let facing = ders.du.cross(ders.dv).dot(outward);
    let opposed = if same_sense {
        certified_hi(facing) < 0.0
    } else {
        certified_lo(facing) > 0.0
    };
    (opposed && arc.is_finite()).then_some(WallTouch { at, arc })
}

/// **Where a wall comes near a plane**: a ball about one of the wall's
/// points, outside which the whole of the wall is more than `m`
/// ([`near_height`]) over the plane through `origin` with outward unit
/// normal `outward`. `None` where the wall is through the plane by `m`,
/// where it comes near it nowhere, and where the chart does not read.
///
/// The chart is halved, and a cell whose height stays over `m` is dropped,
/// as [`wall_touch`]'s first step does. Then only the cells farthest from the
/// ball's center are cut on, as they alone set its radius. It asks no more: not how often the
/// wall comes near, nor how it bends or slants there, nor whether it does so
/// at the chart's border. So the ball holds the near part of a corner that
/// leaves the plane at a slope as it holds a bulge's, and of a wall that
/// comes near twice it holds both, and is as wide as they stand apart.
#[must_use]
pub fn wall_near(
    wall: &NurbsSurface<Interval>,
    origin: Point3<Interval>,
    outward: Vec3<Interval>,
    band: Band,
) -> Option<NearBall> {
    let m = near_height(band);
    let height = Height::of(wall, origin, outward)?;
    let mut kept = height.whole();
    let around = |cells: &[(usize, Rect)]| {
        let hull = |a: (f64, f64), b: (f64, f64)| (a.0.min(b.0), a.1.max(b.1));
        (cells.iter().map(|&(_, part)| part)).reduce(|a, b| (hull(a.0, b.0), hull(a.1, b.1)))
    };
    loop {
        let mut near = Vec::new();
        for &(k, part) in &kept {
            let (is_near, through) = height.cells[k].near(part, m)?;
            if through {
                return None;
            }
            if is_near {
                near.push((k, part));
            }
        }
        kept = near;
        let scale = speeds(wall, around(&kept)?);
        // Each round's cells hold the near part, so the walk may stop at
        // any: a coarser one is a wider ball. A cell too narrow to cut ends
        // it too.
        if kept.len() > NEAR_CELLS {
            break;
        }
        match halved(kept.clone(), scale) {
            Some(cut) => kept = cut,
            None => break,
        }
    }
    // Coarse cells reach further past the near part on one side than on the
    // other, so the center is taken again once the farthest are cut.
    let mut ball = None;
    for _ in 0..CENTERS {
        let w = around(&kept)?;
        let at = (middle(w.0), middle(w.1));
        let center = wall.eval(at_point(at.0), at_point(at.1));
        let (du, dv, _) = wall.rect_jet(w.0, w.1)?;
        let (su, sv, along) = (du.norm(), dv.norm(), du.dot(dv));
        // How far from the center a cell reaches: its middle's distance, and the
        // most its chart runs from there to a corner.
        let reach = |((u0, u1), (v0, v1)): Rect| {
            let (u, v) = (middle((u0, u1)), middle((v0, v1)));
            let half = |lo: f64, c: f64, hi: f64| {
                let c = at_point(c);
                at_point(size(at_point(hi) - c).max(size(c - at_point(lo))))
            };
            let (a, b) = (su * half(u0, u, u1), sv * half(v0, v, v1));
            let cross = at_point(2.0 * size(along)) * half(u0, u, u1) * half(v0, v, v1);
            let from = (wall.eval(at_point(u), at_point(v)) - center).norm();
            let far = certified_hi(from + (a.powi(2) + b.powi(2) + cross).sqrt());
            // A reach that no bracket holds is none.
            if far.is_nan() { f64::INFINITY } else { far }
        };
        let mut reached: Vec<(f64, (usize, Rect))> = (kept.iter())
            .map(|&(k, part)| (reach(part), (k, part)))
            .collect();
        let scale = speeds(wall, w);
        // The farthest cells alone set the radius, so they alone are cut further.
        for _ in 0..FAR_ROUNDS {
            reached.sort_by(|a, b| b.0.total_cmp(&a.0));
            let far = (reached.iter().take(FAR_CELLS)).map(|&(_, cell)| cell);
            // Cells too narrow to cut are left as they are.
            let Some(cut) = halved(far.collect(), scale) else {
                break;
            };
            reached.drain(..reached.len().min(FAR_CELLS));
            for (k, part) in cut {
                if height.cells[k].near(part, m)?.0 {
                    reached.push((reach(part), (k, part)));
                }
            }
        }
        let run = reached.iter().map(|&(far, _)| far).fold(0.0, f64::max);
        // A point of the plane within `m` of the wall is that much further off.
        let radius = certified_hi(at_point(run) + at_point(m));
        if radius.is_finite() && ball.is_none_or(|held: NearBall| radius < held.radius) {
            ball = Some(NearBall { at, radius });
        }
        kept = reached.into_iter().map(|(_, cell)| cell).collect();
    }
    ball
}

/// **The wall's point at a certificate's parameters** ([`WallTouch::at`]),
/// at the wall's own scalar: the parameters are a place the certificate
/// chose, so a wall that moves carries its point along.
#[must_use]
pub fn wall_point<T: SpanLocate>(wall: &NurbsSurface<T>, at: (f64, f64)) -> Point3<T> {
    wall.eval(place(at.0), place(at.1))
}

/// The step from a chosen parameter to the scalar, private to
/// [`wall_point`].
fn place<T: Real>(x: f64) -> T {
    T::from_place(x)
}

#[cfg(test)]
mod rows;
