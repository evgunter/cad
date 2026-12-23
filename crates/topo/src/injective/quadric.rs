//! **The quadric between two spline walls at a tangent edge**: the
//! separator [`super::second_order_edge`] reads where neither face has a
//! carrier it reads ([`super::implicit_of`]).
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
//! `δ` the greatest `|ψ|` on `Z`, `r` the greatest `|ψ_s|` on `Z`, and `m`
//! the least magnitude of `ψ_ss` over the rectangle. Four things are
//! decided:
//! - **the bend is one strict sign over the rectangle**, its sagitta at
//!   tier 3's run past the band ([`super::curves_off`]): the whole cell,
//!   and not only its part near the edge, bends one way;
//! - **the depth** `r²/(2m)` is within ε
//!   ([`super::SELF_INTERSECTION_END_DEPTH`]);
//! - **the edge's own height** `δ` is within ε. It is of third order in the
//!   cell's length on a curved edge, and nothing on a straight one whose
//!   faces keep their normal, so a smaller cell reads a smaller one;
//! - **the two faces bend to opposite sides.**
//!
//! So a common point of the two parts off the edge lies within `δ` and the
//! depth of `ψ`'s zero set on both faces, the concession
//! `docs/DESIGN.md` `[topology.tiers]` makes beside a tangency.
//!
//! **Taylor's theorem steps over no jump of the first derivative**, so a
//! chart with a crease in it is not read ([`smooth`]).
//!
//! **What fails at a point fails in every cell that holds it.** The same
//! reading over `q` alone is asked first ([`parted`]): where the faces'
//! relative curvature there is not past the band, no choice of `ψ` bends
//! both off it by more, and the pair refuses at once.

use geom::SurfaceJet;
use geom_brep::JetFrame;
use geom_core::{Band, Bounds as _, Interval, Lever, Point3, Real as _, Sign, Vec3};

use super::{
    Axis, EndRead, Map, Partials, Presented, SELF_INTERSECTION_END_DEPTH, Side, Surface, at,
    curves_off, is_zero, iv, lift, pmid, unit, vmid,
};

/// A box of a presentation's parameters.
type Rect = ((f64, f64), (f64, f64));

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

/// A face's part beside the edge: its presentation, and the one side of it
/// that holds the edge.
#[derive(Clone, Copy)]
pub(super) struct Beside<'p, 'a> {
    pub(super) p: &'p Presented<'a>,
    pub(super) side: Side,
}

impl Beside<'_, '_> {
    /// The side at its parameter `c` as a box.
    fn point(&self, c: f64) -> Rect {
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

    /// The face's partials at the side's parameter `c`, as numbers.
    fn numbers(&self, c: f64) -> Partials<Vec3<f64>> {
        let (x, y) = self.point(c);
        let j = self.p.partials(x, y);
        Partials {
            x: vmid(j.x),
            y: vmid(j.y),
            xx: vmid(j.xx),
            xy: vmid(j.xy),
            yy: vmid(j.yy),
        }
    }

    /// **The face's jet over a box, in `frame`** ([`geom_brep::spline_jet`]),
    /// its width the box's: `None` off a spline chart's own coordinates.
    fn jet(&self, frame: &JetFrame, (x, y): Rect) -> Option<SurfaceJet<Interval>> {
        match (&self.p.map, self.p.surface) {
            (Map::Chart, Surface::Nurbs(net)) => geom_brep::spline_jet(net, frame, x, y),
            _ => None,
        }
    }
}

/// **A face's second fundamental form toward `n`** in the axes `(t, b)`:
/// `[II(t,t), II(t,b), II(b,b)]` off its chart's partials, in whatever
/// chart. Not finite where the chart is not regular there.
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

/// **Whether a surface's chart is C¹**, so Taylor's theorem holds along
/// its lines with the second derivative's hull: its knots hold no crease
/// run. Only a spline surface is asked.
fn smooth(surface: &Surface<Interval>) -> bool {
    match surface {
        Surface::Nurbs(s) => [s.knot_values_u(), s.knot_values_v()]
            .iter()
            .all(|k| k.structure().crease_runs().next().is_none()),
        _ => false,
    }
}

impl Quadric {
    /// **The mean of the two faces' osculating paraboloids** at the point
    /// of the edge at `x`'s side parameter `cx` and `y`'s `cy`. `None`
    /// where a face is not regular there or their normals are square.
    pub(super) fn between(x: Beside<'_, '_>, cx: f64, y: Beside<'_, '_>, cy: f64) -> Option<Self> {
        let (jx, jy) = (x.numbers(cx), y.numbers(cy));
        let (nx, ny) = (unit(jx.x.cross(jx.y))?, unit(jy.x.cross(jy.y))?);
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
    /// `f.side`'s parameters: `ψ` by Taylor's theorem to second order from
    /// the stretch's middle, and the rate to first.
    ///
    /// Both are near zero there and their derivatives along the edge too,
    /// `ψ` following the edge to third order, so read this way each closes
    /// with the stretch an order or two faster than its own box does.
    fn on_edge(&self, f: Beside<'_, '_>, s: (f64, f64)) -> Option<(Interval, Interval)> {
        let (across, along) = (f.side.axis(), f.along());
        let m = geom::mid_param(s.0, s.1);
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

    /// **The side of `ψ` the face bends to over the box `r`**, whose one
    /// side on the edge is `f.side`'s: `Some` where the module docs' first
    /// three decisions hold there.
    ///
    /// The derivatives on the edge are read on the edge ([`Self::on_edge`]).
    /// A spline's rates over the whole rectangle ([`Presented::jet`]) hold
    /// them too, but there the first derivative is wide by the bend times
    /// the cell's width, and the depth read off it never comes within ε.
    pub(super) fn off(
        &self,
        f: Beside<'_, '_>,
        r: Rect,
        extent: Lever<Interval>,
        band: Band,
    ) -> Option<Sign> {
        let axis = f.side.axis();
        let (height, rate) = self.on_edge(f, f.along().of(r))?;
        if !is_zero(height, band) {
            return None;
        }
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
        let ends = bend.ends()?;
        let least = ends.lo().abs().min(ends.hi().abs());
        crate::order_two::depth_within(SELF_INTERSECTION_END_DEPTH, rate, least, 1.0, band)?;
        Some(if ends.lo() > 0.0 {
            Sign::Positive
        } else {
            Sign::Negative
        })
    }

    /// **Whether the two faces bend off `ψ` to opposite sides**, each over
    /// its own box.
    pub(super) fn parts(
        &self,
        (x, rx): (Beside<'_, '_>, Rect),
        (y, ry): (Beside<'_, '_>, Rect),
        extent: Lever<Interval>,
        band: Band,
    ) -> bool {
        let off = |f, r| self.off(f, r, extent, band);
        off(x, rx)
            .zip(off(y, ry))
            .is_some_and(|(a, b)| a == super::flip(b))
    }
}

/// **A parameter of each side at one point of the edge**: a middle or an
/// end of one side that the other passes too ([`Presented::place`]). Two
/// stretches of one edge that meet hold an end of one of them in common.
/// Which point is found decides nothing: the separator is chosen there.
fn common(x: Beside<'_, '_>, y: Beside<'_, '_>, band: Band) -> Option<(f64, f64)> {
    let stops = |f: Beside<'_, '_>| {
        let (lo, hi) = f.p.span(f.side);
        [geom::mid_param(lo, hi), lo, hi]
    };
    let on = |from: Beside<'_, '_>, c: f64, to: Beside<'_, '_>| {
        let ray = lift(unit(from.numbers(c).along(from.along()))?);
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
/// separator is chosen at is not parted, a chart has a crease, or a face is
/// presented off its chart's own coordinates: every cell that holds the
/// point reads the same.
pub(super) fn parted(
    x: Beside<'_, '_>,
    y: Beside<'_, '_>,
    extent: Lever<Interval>,
    band: Band,
) -> EndRead {
    let read = |f: Beside<'_, '_>| matches!(f.p.map, Map::Chart) && smooth(f.p.surface);
    if !(read(x) && read(y)) {
        return EndRead::Never;
    }
    let Some((cx, cy)) = common(x, y, band) else {
        return EndRead::Undecided;
    };
    let Some(psi) = Quadric::between(x, cx, y, cy) else {
        return EndRead::Undecided;
    };
    if !psi.parts((x, x.point(cx)), (y, y.point(cy)), extent, band) {
        return EndRead::Never;
    }
    if psi.parts((x, (x.p.x, x.p.y)), (y, (y.p.x, y.p.y)), extent, band) {
        EndRead::Parted
    } else {
        EndRead::Undecided
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows;
