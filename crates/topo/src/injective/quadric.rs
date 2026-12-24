//! **The quadric between two spline walls**: the separator read across an
//! edge where neither face has a carrier ([`super::implicit_of`]) and they
//! are tangent, along the whole edge ([`super::second_order_edge`]) or at the
//! vertex where a crease closes to a cusp ([`super::closing_crease`]).
//!
//! **The separator.** At a point `q` of the shared edge, with `n` the
//! faces' common normal there and `(t, b)` unit axes square to it, `t`
//! along the edge, it is the mean of the two faces' osculating
//! paraboloids:
//!
//! `ψ(p) = n·w − ½·H(w)`, `w = p − q`, `H = (II_x + II_y)/2`,
//!
//! `II` a face's second fundamental form at `q` toward `n`, as a form in
//! `(t·w, b·w)`. The two forms differ across the edge alone, by the
//! faces' relative curvature `Δκ`, so each face bends off `ψ` by `Δκ/2`,
//! to its own side.
//!
//! **`ψ` is chosen, not measured.** Its axes and coefficients are `f64`
//! numbers read off the middles of the faces' jets ([`Quadric::between`]).
//! A rounding there chooses a neighbouring separator, and everything the
//! proof needs is then decided of the one chosen, off enclosures.
//!
//! **`ψ` is a height in metres**: `ψ(p − ψ(p)·n) = 0`, so a point stands
//! no farther than `|ψ|` from `ψ`'s zero set, wherever it is.
//!
//! **What parts the pair** ([`Quadric::off`]). Each face is presented by a
//! rectangle whose one side `Z` holds the shared edge. Along a line of the
//! rectangle from `Z`, `s` its distance in chart units, Taylor's theorem
//! with the second derivative enclosed over the whole rectangle gives, on
//! the bend's side,
//!
//! `ψ ≥ −δ − r·s + m·s²/2 ≥ −δ − r²/(2m)`,
//!
//! `δ` the greatest `|ψ|` on `Z`, `r ≥ 0` the most `ψ_s` runs against the
//! bend anywhere on `Z`, and `m` the least magnitude of `ψ_ss` over the
//! rectangle. A rate toward the bend costs nothing: `r = 0`, and `ψ ≥ −δ`.
//!
//! **Why `s ≥ 0` at every point of the face.** The face's part of the cell
//! lies in the rectangle ([`Presented`]), and `Z` is one of its sides, so
//! each point is reached from `Z` by the rectangle's own line across it, run
//! inward. Where the surface runs in space, back over the edge or not, plays
//! no part.
//!
//! With `d = r²/(2m)` the face's depth, four things are decided:
//! - **the bend is one strict sign over the rectangle**, its sagitta at
//!   tier 3's run past the band ([`super::curves_off`]): the whole cell,
//!   and not only its part near the edge, bends one way;
//! - **the two faces bend to opposite sides**;
//! - **the two depths summed** are within ε ([`InjectiveRead::EndDepth`]);
//! - **the edge's two heights summed**, one off each face, are within ε. A
//!   height is of third order in the cell's length on a curved edge, and
//!   nothing on a straight one whose faces keep their normal, so a smaller
//!   cell reads a smaller one.
//!
//! **What is conceded is one ε for the pair, and not one for each face.** At
//! a common point off the edge the first face has `ψ ≥ −δ₁ − d₁` and the
//! second `ψ ≤ δ₂ + d₂`, so the faces overlap across `ψ` by at most
//! `(d₁ + d₂) + (δ₁ + δ₂)`. The depths are what the first order leaves
//! beside a tangency, which `docs/DESIGN.md` `[topology.tiers]` concedes
//! within ε. The heights are the shared edge's own error, held within ε
//! apart from them (`crates/topo/README.md`, "The embedding question").
//!
//! Tier 3's tie at a closing crease's vertex ([`parted_at`]) is of the two
//! rims, which bound the faces there; it adds no distance to these. It is a
//! fact that the arm requires, and no term of its bound.
//!
//! **An end and a closing crease.** Along an end the faces leave the edge in
//! one tangent plane, and the rate is zero but for rounding. Along a crease
//! that closes at a vertex they open from there, each toward its own bend,
//! and `ψ` chosen at the vertex reads that opening as a rate toward it. Were
//! the opening the other way the faces would cross from the vertex on, and
//! the rate is against the bend: a cell is parted only while that crossing
//! is within ε deep. No turn is asked of tier 3, as the rate's own sign says
//! which it is.
//!
//! **Taylor's theorem steps over no jump of the first derivative**, so a
//! cell with a crease inside it is not read ([`Beside::smooth`]). A crease
//! off the edge is left behind by a smaller cell, and one across the edge by
//! a cut on its line: a cell that ends on a crease reads its own side's
//! derivatives alone ([`geom_brep::spline_jet`]). So a crease is never a
//! reason to refuse at once.
//!
//! **What fails at a point fails in every cell that holds it.** The same
//! reading over `q` alone is asked first ([`Quadric::reads`]), and where it
//! fails the pair refuses at once. Two things can fail there:
//! - the faces run against their bends there by more than the depth
//!   concedes, so they cross from the edge on;
//! - their relative curvature `Δκ` is too small for **this separator**.
//!   Each face has to bend past the band off `ψ`, and the two bend off it by
//!   `Δκ` between them, so no choice of `ψ` serves where `Δκ`'s sagitta at
//!   the run is under twice the band. A face's own carrier, off which the
//!   other bends by all of `Δκ`, would part a pair between one band and
//!   two. So a refusal here is a limit of the quadric, and does not say that
//!   the faces do not part.
//!
//! At a closing crease the refusal waits on the faces being tangent at the
//! vertex ([`tangent`]). The tie is of their rims, which may leave along the
//! crease's own line, and then the faces may open there by any angle: a
//! smaller cell reads that at first order.
//!
//! **Why the quadric is not a [`super::Psi`].** A `Psi` is read off a
//! presentation's own enclosures, whose width over a cell is the bend times
//! the cell's: enough for a sign, and never for a depth within ε. Every
//! reading here takes the face's jet in the quadric's own frame, and the
//! edge's by Taylor's theorem along it ([`Quadric::on_edge`]), so
//! [`super::curving`] and the readers of a `Psi` would each need a second
//! path for it.

use geom::SurfaceJet;
use geom_brep::{JetFrame, SplineRect};
use geom_core::{Band, Bounds as _, Interval, Lever, Margin, Point3, Real as _, Sign, Vec3};

use super::{
    Axis, EndRead, InjectiveRead, Map, Partials, Presented, Side, Surface, at, curves_off,
    definite_as, is_zero, iv, lift, pmid, unit, vmid, zero_at,
};

/// **The separator**: `ψ = ν − ½·(tt·τ² + 2·tb·τβ + bb·β²)`, `(τ, β, ν)`
/// a point's coordinates in the frame `(t, b, n)` about `q` (the module
/// docs). Both faces are read in the one frame ([`JetFrame`]), so a jet's
/// components are along `t`, `b` and `n`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Quadric {
    pub(super) frame: JetFrame,
    pub(super) tt: Interval,
    pub(super) tb: Interval,
    pub(super) bb: Interval,
}

/// **How a face stands off the separator** ([`Quadric::off`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct Off {
    /// The side it bends to.
    pub(super) side: Sign,
    /// The greatest `|ψ|` on its edge, metres.
    height: Interval,
    /// How far its rate against the bend could carry it past `ψ` before the
    /// bend overtakes, metres.
    depth: Interval,
}

/// The world's own frame: a jet read in it has the world's components.
pub(super) fn world() -> JetFrame {
    JetFrame::about(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    )
}

/// A face's part beside the edge: its presentation, and the one side of it
/// that holds the edge.
#[derive(Clone, Copy)]
pub(super) struct Beside<'p, 'a> {
    pub(super) p: &'p Presented<'a>,
    pub(super) side: Side,
}

impl Beside<'_, '_> {
    /// The side at its parameter `c` as a box.
    fn point(&self, c: f64) -> SplineRect {
        self.p.side_box(self.side, (c, c))
    }

    /// The axis along the side.
    fn along(&self) -> Axis {
        self.side.axis().other()
    }

    /// The side's image at its parameter `c`.
    fn image(&self, c: f64) -> Point3<Interval> {
        let (x, y) = self.point(c);
        self.p.image(x, y)
    }

    /// The whole cell.
    fn whole(self) -> (Self, SplineRect) {
        (self, (self.p.x, self.p.y))
    }

    /// The side's middle parameter.
    fn middle(&self) -> f64 {
        let (lo, hi) = self.p.span(self.side);
        geom::mid_param(lo, hi)
    }

    /// The face's partials at the side's parameter `c`, as numbers.
    fn numbers(&self, c: f64) -> Option<Partials<Vec3<f64>>> {
        let j = Partials::of(&self.jet(&world(), self.point(c))?);
        Some(Partials {
            x: vmid(j.x),
            y: vmid(j.y),
            xx: vmid(j.xx),
            xy: vmid(j.xy),
            yy: vmid(j.yy),
        })
    }

    /// The net, where the face is a spline presented in its own chart.
    fn net(&self) -> Option<&geom::NurbsSurface<Interval>> {
        match (&self.p.map, self.p.surface) {
            (Map::Chart, Surface::Nurbs(net)) => Some(net),
            _ => None,
        }
    }

    /// **The face's jet over a box, in `frame`, from inside its cell**
    /// ([`geom_brep::spline_jet`]), its width the box's.
    fn jet(&self, frame: &JetFrame, r: SplineRect) -> Option<SurfaceJet<Interval>> {
        geom_brep::spline_jet(self.net()?, frame, r, self.whole().1)
    }

    /// **Whether the chart is C¹ inside the cell**, so Taylor's theorem
    /// holds along its lines with the second derivative's hull.
    fn smooth(&self) -> bool {
        self.net()
            .is_some_and(|net| geom_brep::spline_is_c1_in(net, self.whole().1))
    }
}

/// **A face's second fundamental form toward `n`** in the axes `(t, b)`:
/// `[II(t,t), II(t,b), II(b,b)]` off its chart's partials, in whatever
/// chart. Not finite where the chart is not regular there. (`geom_brep`'s
/// own forms are along the chart's axes, toward the chart's own normal, and
/// serve that crate's curvature bounds; the two faces' have to be read in one
/// pair of axes toward one normal to be averaged.)
fn form(j: &Partials<Vec3<f64>>, n: Vec3<f64>, t: Vec3<f64>, b: Vec3<f64>) -> [f64; 3] {
    // The chart's velocities in the axes are the columns of `J`; its
    // inverse's columns are the axes in the chart.
    let (a11, a12, a21, a22) = (t.dot(j.x), t.dot(j.y), b.dot(j.x), b.dot(j.y));
    let det = a11 * a22 - a12 * a21;
    let (along, across) = ([a22 / det, -a21 / det], [-a12 / det, a11 / det]);
    let (l, m, k) = (n.dot(j.xx), n.dot(j.xy), n.dot(j.yy));
    let of = |v: [f64; 2], w: [f64; 2]| {
        l * v[0] * w[0] + m * (v[0] * w[1] + v[1] * w[0]) + k * v[1] * w[1]
    };
    [of(along, along), of(along, across), of(across, across)]
}

/// The chart's unit normal, as a number.
fn normal(j: &Partials<Vec3<f64>>) -> Option<Vec3<f64>> {
    unit(j.x.cross(j.y))
}

impl Quadric {
    /// **The mean of the two faces' osculating paraboloids** at the point
    /// of the edge at `x`'s side parameter `cx` and `y`'s `cy`. `None`
    /// where a face is not regular there or their normals are square.
    pub(super) fn between(x: Beside<'_, '_>, cx: f64, y: Beside<'_, '_>, cy: f64) -> Option<Self> {
        let (jx, jy) = (x.numbers(cx)?, y.numbers(cy)?);
        let (nx, ny) = (normal(&jx)?, normal(&jy)?);
        // The normals as one line: which way it points decides nothing.
        let n = unit(if nx.dot(ny) < 0.0 { nx - ny } else { nx + ny })?;
        let along = jx.along(x.along());
        let t = unit(along - n * n.dot(along))?;
        let b = n.cross(t);
        let (fx, fy) = (form(&jx, n, t, b), form(&jy, n, t, b));
        let [tt, tb, bb] = core::array::from_fn(|i| geom::mid_param(fx[i], fy[i]));
        [tt, tb, bb].iter().all(|h| h.is_finite()).then(|| Self {
            frame: JetFrame::about(pmid(x.image(cx)), n, t),
            tt: at(tt),
            tb: at(tb),
            bb: at(bb),
        })
    }

    /// `½H`'s gradient at the point `w`, along `t` and `b`.
    fn turned(&self, w: Vec3<Interval>) -> [Interval; 2] {
        [self.tt * w.x + self.tb * w.y, self.tb * w.x + self.bb * w.y]
    }

    /// `ψ` at the point `w`, metres along `n`.
    fn value(&self, w: Vec3<Interval>) -> Interval {
        let quadratic =
            self.tt * w.x.powi(2) + self.tb * w.x * w.y * at(2.0) + self.bb * w.y.powi(2);
        w.z - quadratic * at(0.5)
    }

    /// `ψ`'s rate at the point `w` along `v`.
    fn rate(&self, w: Vec3<Interval>, v: Vec3<Interval>) -> Interval {
        let [gt, gb] = self.turned(w);
        v.z - gt * v.x - gb * v.y
    }

    /// `ψ`'s second derivative at the point `w` along the chart's
    /// directions of velocities `v` and `u`, `a` the chart's second partial
    /// along the two.
    fn second(
        &self,
        w: Vec3<Interval>,
        (v, u): (Vec3<Interval>, Vec3<Interval>),
        a: Vec3<Interval>,
    ) -> Interval {
        let form = self.tt * v.x * u.x + self.tb * (v.x * u.y + v.y * u.x) + self.bb * v.y * u.y;
        self.rate(w, a) - form
    }

    /// `|∇ψ|` at the point `w`.
    fn gradient_norm(&self, w: Vec3<Interval>) -> Interval {
        let [gt, gb] = self.turned(w);
        (at(1.0) + gt.powi(2) + gb.powi(2)).sqrt()
    }

    /// **`ψ` and its rate across, on the edge** over the stretch `s` of
    /// `f.side`'s parameters, by Taylor's theorem from the point `m` of it:
    /// `ψ` to second order, and the rate to first.
    ///
    /// Where `ψ` is chosen on the stretch both are near zero, and their
    /// derivatives along the edge too, as `ψ` follows the edge to third
    /// order: read so, each closes with the stretch an order or two faster
    /// than its own box does. From the end of a closing crease the rate
    /// grows from nothing, so its derivative's sign is its own.
    fn on_edge(&self, f: Beside<'_, '_>, s: (f64, f64), m: f64) -> Option<(Interval, Interval)> {
        let (across, along) = (f.side.axis(), f.along());
        let step = iv(s) - at(m);
        let jet = |r| f.jet(&self.frame, r);
        let (mid, all) = (jet(f.point(m))?, jet(f.p.side_box(f.side, s))?);
        let (cm, ca) = (mid.point - Point3::origin(), all.point - Point3::origin());
        let (jm, ja) = (Partials::of(&mid), Partials::of(&all));
        let (vm, va) = (jm.along(along), ja.along(along));
        let bend = self.second(ca, (va, va), ja.twice(along));
        let height = self.value(cm) + self.rate(cm, vm) * step + bend * step.powi(2) * at(0.5);
        let turn = self.second(ca, (va, ja.along(across)), ja.xy);
        Some((height, self.rate(cm, jm.along(across)) + turn * step))
    }

    /// **How the face stands off `ψ` over the box `r`**, whose one side on
    /// the edge is `f.side`'s: `Some` where its bend there is one strict sign
    /// past the band. What it concedes is decided with the other face's
    /// ([`Self::parts`]). `from` is the point of the edge that is read off
    /// ([`Self::on_edge`]), on the box's side.
    ///
    /// The derivatives on the edge are read on the edge ([`Self::on_edge`]).
    /// A spline's rates over the whole rectangle ([`Presented::jet`]) hold
    /// them too, but there the first derivative is wide by the bend times
    /// the cell's width, and the depth read off it never comes within ε.
    pub(super) fn off(
        &self,
        (f, r): (Beside<'_, '_>, SplineRect),
        from: f64,
        extent: Lever<Interval>,
        band: Band,
    ) -> Option<Off> {
        let axis = f.side.axis();
        let (height, rate) = self.on_edge(f, f.along().of(r), from)?;
        let jet = f.jet(&self.frame, r)?;
        let c = jet.point - Point3::origin();
        let j = Partials::of(&jet);
        let v = j.along(axis);
        let bend = self.second(c, (v, v), j.twice(axis));
        let kappa = bend / (self.gradient_norm(c) * v.norm_squared());
        if !curves_off(kappa, Some(extent), band) {
            return None;
        }
        // One strict sign: the comparison above reads the least magnitude,
        // and an enclosure holding zero has none.
        let bend = bend.ends()?;
        let least = bend.lo().abs().min(bend.hi().abs());
        let toward = if bend.lo() > 0.0 { 1.0 } else { -1.0 };
        // The rate inward, toward the bend; what is below zero is against.
        let inward: f64 = f.side.into();
        let rate = (rate * at(inward * toward)).ends()?;
        Some(Off {
            side: if toward > 0.0 {
                Sign::Positive
            } else {
                Sign::Negative
            },
            height: at(height.ends()?.mag()),
            depth: crate::order_two::depth((-rate.lo()).max(0.0), least, 1.0)?,
        })
    }

    /// **Whether `ψ` parts the two faces**, each over its own box: they bend
    /// off it to opposite sides, and their depths, and their heights, are
    /// each within ε summed (the module docs).
    pub(super) fn parts(
        &self,
        x: (Beside<'_, '_>, SplineRect),
        y: (Beside<'_, '_>, SplineRect),
        [from_x, from_y]: [f64; 2],
        extent: Lever<Interval>,
        band: Band,
    ) -> bool {
        self.off(x, from_x, extent, band)
            .zip(self.off(y, from_y, extent, band))
            .is_some_and(|(a, b)| {
                a.side == super::flip(b.side)
                    && is_zero(a.height + b.height, band)
                    && zero_at(InjectiveRead::EndDepth, a.depth + b.depth, band)
            })
    }

    /// **What `ψ`, chosen where the sides are at `chosen`, reads of the
    /// pair**: [`EndRead::Never`] where it does not part them at that point
    /// alone, which every cell that holds the point reads too; else whether it
    /// parts them over their whole cells, their edges read off `from`
    /// ([`Self::on_edge`]).
    fn reads(
        &self,
        (x, y): (Beside<'_, '_>, Beside<'_, '_>),
        chosen: [f64; 2],
        from: [f64; 2],
        extent: Lever<Interval>,
        band: Band,
    ) -> EndRead {
        let at = [(x, x.point(chosen[0])), (y, y.point(chosen[1]))];
        if !self.parts(at[0], at[1], chosen, extent, band) {
            EndRead::Never
        } else if self.parts(x.whole(), y.whole(), from, extent, band) {
            EndRead::Parted
        } else {
            EndRead::Undecided
        }
    }
}

/// **A parameter of each side at one point of the edge**: a middle or an
/// end of one side that the other passes too ([`Presented::place`]). Two
/// stretches of one edge that meet hold an end of one of them in common.
///
/// The separator is chosen there, so which point is found decides nothing of
/// what a certificate says. It can decide whether a pair refuses at once or
/// splits: a pair that fails at one point of the edge and not at another
/// refuses at once where the first is found.
fn common(x: Beside<'_, '_>, y: Beside<'_, '_>, band: Band) -> Option<(f64, f64)> {
    let stops = |f: Beside<'_, '_>| {
        let (lo, hi) = f.p.span(f.side);
        [f.middle(), lo, hi]
    };
    let on = |from: Beside<'_, '_>, c: f64, to: Beside<'_, '_>| {
        let ray = lift(unit(from.numbers(c)?.along(from.along()))?);
        to.p.place(to.side, from.image(c), ray, band)
    };
    let (sx, sy) = (stops(x), stops(y));
    (0..3).find_map(|i| {
        on(x, sx[i], y)
            .map(|c| (sx[i], c))
            .or_else(|| on(y, sy[i], x).map(|c| (c, sy[i])))
    })
}

/// **Two spline faces beside a tangent edge, read by the quadric between
/// them** (the module docs). [`EndRead::Never`] where the point the
/// separator is chosen at is not parted, or a face is presented off its
/// chart's own coordinates: every cell that holds the point reads the same.
/// A cell with a crease inside it is left to a smaller one.
pub(super) fn parted(
    x: Beside<'_, '_>,
    y: Beside<'_, '_>,
    extent: Lever<Interval>,
    band: Band,
) -> EndRead {
    if x.net().is_none() || y.net().is_none() {
        return EndRead::Never;
    }
    if !(x.smooth() && y.smooth()) {
        return EndRead::Undecided;
    }
    let Some((cx, cy)) = common(x, y, band) else {
        return EndRead::Undecided;
    };
    let Some(psi) = Quadric::between(x, cx, y, cy) else {
        return EndRead::Undecided;
    };
    psi.reads((x, y), [cx, cy], [x.middle(), y.middle()], extent, band)
}

/// **Two spline faces beside a crease that closes at the vertex at `v`**,
/// read by the quadric chosen there (the module docs, "An end and a closing
/// crease"). Both sides end at `v` within the band, or it reads nothing, as
/// of a face that is no spline in its own chart.
///
/// [`EndRead::Never`] where it does not part them at `v` itself and they are
/// tangent there ([`tangent`]). A pair parted at `v` and not over the cell may
/// be parted in a smaller one, as the opening is less there.
pub(super) fn parted_at(
    x: Beside<'_, '_>,
    y: Beside<'_, '_>,
    v: Point3<Interval>,
    extent: Lever<Interval>,
    band: Band,
) -> EndRead {
    let end = |f: Beside<'_, '_>| {
        let (lo, hi) = f.p.span(f.side);
        f.smooth()
            .then(|| {
                [lo, hi]
                    .into_iter()
                    .find(|&c| is_zero((f.image(c) - v).norm(), band))
            })
            .flatten()
    };
    let (Some(cx), Some(cy)) = (end(x), end(y)) else {
        return EndRead::Undecided;
    };
    let Some(psi) = Quadric::between(x, cx, y, cy) else {
        return EndRead::Undecided;
    };
    match psi.reads((x, y), [cx, cy], [cx, cy], extent, band) {
        EndRead::Never if !tangent((x, cx), (y, cy), extent, band) => EndRead::Undecided,
        read => read,
    }
}

/// **Whether the two faces are tangent at one point of their edge**: the sine
/// between their normals there, levered at the run, is not past the band
/// ([`InjectiveRead::Departure`]). [`super::parts`] asks a sine past it, so
/// no first-order separator parts them there in any cell. The normals are
/// numbers: this says only whether a pair refuses at once or
/// splits, and nothing of what a certificate says.
fn tangent(
    (x, cx): (Beside<'_, '_>, f64),
    (y, cy): (Beside<'_, '_>, f64),
    extent: Lever<Interval>,
    band: Band,
) -> bool {
    let of = |f: Beside<'_, '_>, c| normal(&f.numbers(c)?);
    of(x, cx).zip(of(y, cy)).is_some_and(|(n, m)| {
        let sine = Margin::levered(at(n.cross(m).norm()), extent);
        definite_as(InjectiveRead::Departure, sine, band).is_none()
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(super) mod rows;
