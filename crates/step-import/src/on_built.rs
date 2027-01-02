//! **The printed carrier on its built one** (`docs/DESIGN.md` `[import]`
//! step 2): the importer verifies that the curve the file printed lies
//! within ε_in of the edge's description, then rebuilds from the
//! description. The build ([`crate::build`]) constructs each edge's
//! carrier from its description; this module answers the verification as
//! one number, a CERTIFIED upper bound in metres on the distance of every
//! point of the printed carrier over its trim from the built carrier's
//! locus, read at the file's band by the one decision
//! `step_edge_on_description`. That distance stands for the one from the
//! description, which it bounds, and may be far the larger: two curves each
//! within ε_in of two walls that cross at a small angle stand apart by ε_in
//! over its sine. An edge that this number refuses there is read off its
//! walls (`crate::build`'s `own_piece`).
//!
//! The certificate reads the locus alone: what the printed carrier is
//! evidence of, never its parameter. **One general certificate serves
//! every pair** ([`crate::stand_off`]): it cuts the trim into pieces,
//! encloses the printed carrier's difference from the built one on each,
//! and refines until the bound is settled. **The closed forms below are
//! special cases kept for what they add**: each reads its pair at the
//! rounding of its own arithmetic, where the general one stops at its
//! resolution, and in one evaluation. Neither is sampled, and the lesser
//! of the two is the answer, so a closed form that reads its pair loosely
//! decides nothing. One inside the band's zero also stops the general one,
//! once a printed point is proved to stand about as far.
//!
//! - **any printed carrier on a built line**: the farthest from the
//!   line of the printed carrier's cover over its trim
//!   ([`geom::Curve3::cover_over`] at the certification scalar: a
//!   spline's pieces' nets over the window, a line's segment, a conic's
//!   arc), which holds every point of the trim. The distance from a line
//!   is convex, so a net's farthest vertex bounds its hull;
//! - **a printed spline on a built circle**: the ring composites of the
//!   curve recognizer ([`crate::recognize_curve`], INV-C1 and INV-C2)
//!   built over the printed spline and cut at its trim's ends
//!   ([`crate::recognize_curve::circle_locus_within`]), so the sup is
//!   over exactly the spans the edge uses. The built circle's frame is
//!   read as exact, as the recognizer reads its own estimate
//!   (`docs/DESIGN.md` `[simple.conditioned]`);
//! - **a printed spline on a spline of its own basis** (degree, knots and
//!   weights bit for bit: a wall's column that the file repeats, exactly or
//!   to the digits it prints): the farthest pair of their controls
//!   ([`same_basis_gap`]);
//! - **a printed circle's arc on a built circle**: the extremes over the
//!   trim of two sinusoids ([`arc_on_circle`]);
//! - **any other printed conic on a built conic**: each
//!   carrier is `c + cos θ·A + sin θ·B` for a centre `c` and conjugate
//!   semi-diameters `A`, `B`, and `θ ↦ Q(θ)` names a point of the built
//!   conic for every θ under each of its own reparameterizations chosen
//!   below. So `|P(θ) − Q(θ)| ≤ |c₁ − c₂| + |A₁ − A₂| + |B₁ − B₂|` bounds
//!   the distance of every printed point from the built conic, over the
//!   whole printed conic and so over its trim. The built circle's `A₂`
//!   is the printed seam direction projected into its plane, at the
//!   built radius. A built ellipse's pair is the best of its principal
//!   pairings `(±a·u, ±b·v)`, `(±b·v, ±a·u)` and of the turns
//!   `(c·A₂ + s·B₂, ±(c·B₂ − s·A₂))`, `c² + s² = 1`, that come nearest
//!   `(A₁, B₁)` in the least squares, one for each sense: two ellipses
//!   near a circle can share a locus to within ε and have their axes
//!   anywhere, so their axes say nothing of the distance. The frames'
//!   `f64` closed forms are read as exact; the sums are outward.
//!
//! A built carrier is its whole locus, a line infinite: the trim is the
//! vertices' to keep, and the bound says how far the printed carrier
//! stands off the locus, not where along it.
//!
//! **What is exact and what is not.** The sums and roots are outward at
//! `Interval`. Three steps are `f64` closed forms read as exact, each off
//! by a few units in the last place of the quantity it forms: the built
//! and printed frames, as everywhere in this crate; the arc arm's
//! `sin_cos` at the trim's ends; and its critical direction, read off the
//! coefficients' middles, with a slack derived from their widths (both
//! values are taken where the amplitude does not read apart from zero).
//!
//! **Only a proved distance says the printed carrier misses**
//! ([`StandOff::proved`]). A bound from above past the band is no evidence
//! that it stands off, and a build reading neither one refuses as a limit
//! of the kernel's rather than as the file's.

// The `!(a > b)` forms are deliberate, NaN-catching negations: a NaN
// quantity refuses, where the positive form would accept it.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use geom::{Curve3, NurbsCurve3};
use geom_core::interval::certification::Certification as _;
use geom_core::interval::{certified_hi, max_bound, middle_of, norm_sup};
use geom_core::scalar_map::Included as _;
use geom_core::{Bounds, Ends, Interval, Point3, Vec3};

use crate::entities::EdgeSpec;
use crate::interpret::FileBand;
use crate::recognize_curve::circle_locus_within;
use crate::stand_off::{StandOff, settled, stand_off_below};

/// **How far the printed carrier stands off `built` over its trim**: the
/// lesser of its pair's closed form ([`closed_form`]), where one serves
/// it, and the general certificate ([`crate::stand_off`]), which serves
/// every pair and is run where the closed form does not settle the reading
/// alone. Both are bounds over the whole trim, so the lesser is one.
pub(crate) fn printed_on(spec: &EdgeSpec, built: &Curve3<f64>, file: FileBand) -> StandOff {
    printed_within(spec, built, file.band().zero())
}

/// [`printed_on`], read for a band of `zero`.
pub(crate) fn printed_within(spec: &EdgeSpec, built: &Curve3<f64>, zero: f64) -> StandOff {
    let closed = StandOff {
        sup: closed_form(spec, built)
            .filter(|sup| !sup.is_nan())
            .unwrap_or(f64::INFINITY),
        proved: 0.0,
        ran_out: None,
    };
    // Two splines have a closed form on one basis alone. It says nothing of
    // how loose it is, and inside the zero it decides: a search would only
    // bring the move reported closer, at many times the import's cost.
    let by_controls = matches!((&spec.carrier, built), (Curve3::Nurbs(_), Curve3::Nurbs(_)));
    if settled(closed, zero) || (by_controls && closed.sup <= zero) {
        return closed;
    }
    // A closed form inside the zero decides; the search says how loose it is.
    let read = stand_off_below((&spec.carrier, (spec.t0, spec.t1)), built, closed.sup, zero);
    StandOff {
        sup: read.sup.min(closed.sup),
        ..read
    }
}

/// The pair's closed form, a certified sup of the printed carrier's
/// distance from `built` over its trim (module docs). `None` where no arm
/// serves the pair, and non-finite where the arm that does certifies
/// nothing.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn closed_form(spec: &EdgeSpec, built: &Curve3<f64>) -> Option<f64> {
    let trim = (spec.t0, spec.t1);
    let line = match built {
        Curve3::Line(line) => Some(*line),
        _ => None,
    };
    if let Some(line) = line {
        return Some(printed_off_line(spec, line));
    }
    let bound = match (&spec.carrier, built) {
        (Curve3::Nurbs(printed), Curve3::Circle(circle)) => circle_locus_within(
            printed,
            (circle.frame().origin(), circle.axis(), circle.radius()),
            trim,
        ),
        (Curve3::Nurbs(printed), Curve3::Nurbs(built)) => {
            return same_basis_gap(printed, built, trim);
        }
        (Curve3::Circle(printed), Curve3::Circle(built)) => arc_on_circle(printed, trim, built),
        (printed, built) => {
            let (Some(printed), Some(built)) = (Conic::of(printed), Conic::of(built)) else {
                return None;
            };
            built.bound_from(&printed)
        }
    };
    Some(bound)
}

/// Whether two splines are one bit for bit: knots, controls and weights. A
/// knot at zero is one knot in either sign, since running a column back
/// negates it.
pub(crate) fn bitwise_twin(a: &NurbsCurve3<f64>, b: &NurbsCurve3<f64>) -> bool {
    let bits3 = |p: &Point3<f64>| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()];
    same_basis(a, b)
        && a.control()
            .iter()
            .zip(b.control())
            .all(|(x, y)| bits3(x) == bits3(y))
}

/// Whether two splines have one basis bit for bit: degree, knots and
/// weights, and so as many controls. A knot at zero is one knot in either
/// sign.
fn same_basis(a: &NurbsCurve3<f64>, b: &NurbsCurve3<f64>) -> bool {
    let same = |x: &[f64], y: &[f64]| {
        x.len() == y.len() && x.iter().zip(y).all(|(x, y)| x.to_bits() == y.to_bits())
    };
    let (ka, kb) = (a.knots_f64_interim(), b.knots_f64_interim());
    ka.degree() == kb.degree()
        && ka.knots().len() == kb.knots().len()
        && ka.knots().iter().zip(kb.knots()).all(|(x, y)| x == y)
        && same(a.weights(), b.weights())
        && a.control().len() == b.control().len()
}

/// **How far two trims of one analytic kind stand apart, both ways**, in one
/// evaluation: a certified bound, in metres, on the distance of every point of
/// each from the other. `None` for any other pair. It may be loose, and it is
/// never less than the distance, so past a band it says nothing.
///
/// Each point of one is paired with a point of the other, from start to end:
///
/// - two lines, by their share of the length: the pair's difference is linear
///   in it, so it is greatest at an end;
/// - two conics, by the angle `u` from the start. Each is
///   `c + cos u·A + sin u·B` there, `A` and `B` its semi-diameters at its own
///   start, so a pair stands within `|c₁ − c₂| + |A₁ − A₂| + |B₁ − B₂|`; and
///   what one runs on past the other's end is no longer than the angle left
///   by its greatest speed, `|A| + |B|` at most.
///
/// Two arcs of one circle between the same ends, the one way round and the
/// other, have opposite `B`, and stand apart by the diameter here.
pub(crate) fn one_kind_apart(
    (printed, (t0, t1)): crate::stand_off::Trim<'_>,
    (built, (b0, b1)): crate::stand_off::Trim<'_>,
) -> Option<f64> {
    let conic = |c: &Curve3<f64>| matches!(c, Curve3::Circle(_) | Curve3::Ellipse(_));
    let lines = matches!((printed, built), (Curve3::Line(_), Curve3::Line(_)));
    if !lines && !(conic(printed) && conic(built)) {
        return None;
    }
    let (p, q) = (printed.included::<Interval>(), built.included::<Interval>());
    let at = Interval::point;
    let gap = |a: [Interval; 3], b: [Interval; 3]| norm_sup(&sub(a, b));
    if lines {
        let ends = [(t0, b0), (t1, b1)];
        let off = ends.map(|(t, b)| gap(p.eval(at(t)).to_array(), q.eval(at(b)).to_array()));
        return Some(max_bound(off[0], off[1]));
    }
    // The centre is the point and its second derivative added: `A` is that
    // derivative turned about.
    let start = |c: &Curve3<Interval>, t: f64| {
        let (a, b) = (c.deriv2(at(t)), c.deriv(at(t)));
        ((c.eval(at(t)) + a).to_array(), a.to_array(), b.to_array())
    };
    let ((c1, a1, d1), (c2, a2, d2)) = (start(&p, t0), start(&q, b0));
    let left = (at(t1) - at(t0)) - (at(b1) - at(b0));
    let speed = [norm_sup(&a1), norm_sup(&a2), norm_sup(&d1), norm_sup(&d2)];
    let speed = at(max_bound(speed[0], speed[1])) + at(max_bound(speed[2], speed[3]));
    let past = left * speed;
    let past = max_bound(certified_hi(past), certified_hi(-past));
    let sum = at(gap(c1, c2)) + at(gap(a1, a2)) + at(gap(d1, d2)) + at(past);
    Some(certified_hi(sum))
}

/// Whether the printed carrier is the built spline to the digits printed:
/// on its basis, its trim holding the built one, and within `zero` of it at
/// every one parameter.
pub(crate) fn repeats(
    spec: &EdgeSpec,
    (built, (b0, b1)): crate::stand_off::Trim<'_>,
    zero: f64,
) -> bool {
    let (Curve3::Nurbs(printed), Curve3::Nurbs(on)) = (&spec.carrier, built) else {
        return false;
    };
    let gap = same_basis_gap(printed, on, (spec.t0, spec.t1));
    spec.t0 <= b0 && b1 <= spec.t1 && gap.is_some_and(|sup| sup <= zero)
}

/// **Two splines on one basis over a trim**: at each parameter they stand
/// apart by at most their farthest pair of controls. With one degree, one
/// knot vector and one set of weights (bit for bit) the two are
/// `Σ Rᵢ(t) pᵢ` and `Σ Rᵢ(t) qᵢ` for the same functions `Rᵢ`, so
/// `|P(t) − Q(t)| = |Σ Rᵢ(t) (pᵢ − qᵢ)| ≤ maxᵢ |pᵢ − qᵢ|`: where every weight
/// is positive the `Rᵢ` are not negative and sum to one at every `t` of the
/// domain. The differences and their norms are outward. `None` where the
/// bases differ, a weight is not positive, or the trim leaves the domain.
///
/// It bounds each curve's distance from the other, `t` against `t`, so it
/// serves a trim of either read on the other over the same parameters.
pub(crate) fn same_basis_gap(
    a: &NurbsCurve3<f64>,
    b: &NurbsCurve3<f64>,
    (t0, t1): (f64, f64),
) -> Option<f64> {
    let (lo, hi) = a.domain();
    let inside = lo <= t0 && t0 <= t1 && t1 <= hi;
    if !inside || !a.weights().iter().all(|&w| w > 0.0) || !same_basis(a, b) {
        return None;
    }
    let gap = |(&p, &q)| norm_sup(&sub(pt(p), pt(q)));
    let controls = a.control().iter().zip(b.control());
    Some(controls.map(gap).fold(0.0, max_bound))
}

/// **The printed carrier over its trim, read where its cover holds it**:
/// the carrier at the certification scalar, exact, and its cover over
/// the trim ([`Curve3::cover_over`]: a spline's pieces' nets over the
/// window, a line's segment, a conic's arc), which holds every point the
/// trim does. `None` where no cover is read.
fn trim_cover(spec: &EdgeSpec) -> Option<geom::cover::Cover<Interval>> {
    let carrier = geom_core::scalar_map::Included::included::<geom_core::Interval>(&spec.carrier);
    let window = geom::cover::ParamWindow::new(Interval::point(spec.t0), Interval::point(spec.t1));
    carrier.cover_over(window).ok()
}

/// A built line at the certification scalar: its origin exact, and its
/// direction an enclosure of the `f64` direction's normalization
/// (`UnitVec3`'s walk), the same point set, since a
/// line's distance reads its direction only up to length.
fn exact_line(origin: Point3<f64>, dir: geom_core::UnitVec3<f64>) -> geom::Line<Interval> {
    let [ox, oy, oz] = pt(origin);
    geom::Line {
        origin: Point3::new(ox, oy, oz),
        dir: geom_core::scalar_map::Included::included::<geom_core::Interval>(&dir),
    }
}

/// **The printed carrier's farthest from a built line over its trim**:
/// its trim cover's farthest from the line
/// ([`geom::cover::Cover::farthest_from`]), read outward. Every printed
/// point lies in the cover, so none stands farther. `NaN` where no cover
/// is read.
fn printed_off_line(spec: &EdgeSpec, line: geom::Line<f64>) -> f64 {
    let site = geom::cover::Site::Line(exact_line(line.origin, line.dir));
    trim_cover(spec).map_or(f64::NAN, |cover| certified_hi(cover.farthest_from(&site)))
}

/// The componentwise enclosure of `p` (exact).
fn pt(p: Point3<f64>) -> [Interval; 3] {
    [p.x, p.y, p.z].map(Interval::point)
}

/// The componentwise enclosure of `v` (exact).
fn vc(v: Vec3<f64>) -> [Interval; 3] {
    [v.x, v.y, v.z].map(Interval::point)
}

/// `a − b`, componentwise and outward.
fn sub(a: [Interval; 3], b: [Interval; 3]) -> [Interval; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// **A printed circle's arc on a built circle**, over the arc's trim
/// `[t0, t1]` alone (module docs). Write a printed point as
/// `P(θ) = c₁ + r₁(cos θ·u + sin θ·v)`. Its height over the built plane,
/// `h = (P − c₂)·n`, and its squared distance from the built centre,
/// `S = |P − c₂|²`, are each `α + β cos θ + γ sin θ`, a sinusoid whose
/// extremes over an interval of θ lie at the interval's ends or at
/// `α ± √(β² + γ²)` where its critical angle lies inside; both critical
/// values are taken wherever the angle is within a slack of the trim, so
/// the candidates bound each quantity over the trim. The distance from
/// the built circle is `hypot(h, ρ − r₂)` with `ρ² = S − h²`, so it is
/// at most `hypot(max |h|, max(r₂ − ρ_min, ρ_max − r₂))`, with
/// `ρ_min² ≥ S_min − max h²` and `ρ_max² ≤ S_max`. The circles' frames
/// and their `f64` closed forms are read as exact; every sum is outward.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md); and libm's trig, since a certification file may not name Real (certification-doors)"
)]
fn arc_on_circle(
    printed: &geom::Circle<f64>,
    (t0, t1): (f64, f64),
    built: &geom::Circle<f64>,
) -> f64 {
    let iv = Interval::point;
    let (c1, u, n1, r1) = (
        printed.frame().origin(),
        printed.u_ref(),
        printed.axis(),
        printed.radius(),
    );
    let v = n1.cross(u);
    let v_dir = v;
    let (c2, n, r2) = (built.frame().origin(), built.axis(), built.radius());
    let off = sub(pt(c1), pt(c2));
    let (u, v, n) = (vc(u), vc(v), vc(n));
    let dot = geom_core::interval::dot;
    let r = iv(r1);
    // h = α + β cos θ + γ sin θ; S = A + B cos θ + C sin θ.
    let (alpha, beta, gamma) = (dot(&off, &n), r * dot(&u, &n), r * dot(&v, &n));
    let big_a = geom_core::interval::norm_sq(&off) + r.sqr();
    let (big_b, big_c) = (iv(2.0) * r * dot(&off, &u), iv(2.0) * r * dot(&off, &v));
    let at = |theta: f64| {
        let (sn, cs) = (libm::sin(theta), libm::cos(theta));
        (iv(cs), iv(sn))
    };
    let period = geom::conic_period::<f64>().length();
    // Whether the printed point along `(cos, sin)` lies within `slack` of
    // the trim, its angle read through the circle's own azimuth.
    let inside = |(cs, sn): (f64, f64), slack: f64| {
        let q = c1 + printed.u_ref() * cs + v_dir * sn;
        let theta = geom::Conic::azimuth(printed, q).near(0.0);
        t1 - t0 >= period - slack || printed.period().above(theta, t0 - slack) <= t1 + slack
    };
    let extremes = |a: Interval, b: Interval, c: Interval| {
        let mut values = Vec::with_capacity(4);
        for t in [t0, t1] {
            let (cs, sn) = at(t);
            values.push(a + b * cs + c * sn);
        }
        let amp = (b.sqr() + c.sqr()).sqrt();
        // The critical direction is read off the coefficients' middles:
        // it is off the true one by at most their widths over the
        // amplitude, in radians, so the slack is four times that plus a
        // margin for the azimuth's own rounding. Where the amplitude is
        // not certified apart from zero the direction means nothing and
        // both values are taken.
        let slack = amp
            .ends()
            .filter(|amp| amp.lo() > 0.0)
            .map_or(f64::INFINITY, |amp| {
                (4.0 * (b.width() + c.width()) / amp.lo()).max(1e-9)
            });
        let (bm, cm) = (middle_of(b), middle_of(c));
        if bm.is_nan() || cm.is_nan() || !slack.is_finite() || slack >= 1.0 {
            values.push(a + amp);
            values.push(a - amp);
            return values;
        }
        if inside((bm, cm), slack) {
            values.push(a + amp);
        }
        if inside((-bm, -cm), slack) {
            values.push(a - amp);
        }
        values
    };
    let hs = extremes(alpha, beta, gamma);
    let ss = extremes(big_a, big_b, big_c);
    let h_max = hs.iter().map(|h| h.mag()).fold(0.0_f64, max_bound);
    let Some(ss) = ss.iter().map(|x| x.ends()).collect::<Option<Vec<_>>>() else {
        return f64::NAN;
    };
    let s_min = ss.iter().map(|x| x.lo()).fold(f64::INFINITY, f64::min);
    let s_max = ss.iter().map(|x| x.hi()).fold(0.0_f64, f64::max);
    // The nearest the arc comes to the built axis, zero where the bound
    // reaches it.
    let rho_min = (iv(s_min) - iv(h_max).sqr())
        .ends()
        .filter(|inner| inner.lo() > 0.0)
        .and_then(|inner| Interval::from(inner).sqrt().ends())
        .map_or(0.0, Ends::lo);
    let rho_max = certified_hi(iv(s_max).sqrt());
    let radial = max_bound(
        max_bound(
            certified_hi(iv(r2) - iv(rho_min)),
            certified_hi(iv(rho_max) - iv(r2)),
        ),
        0.0,
    );
    certified_hi((iv(h_max).sqr() + iv(radial).sqr()).sqrt())
}

/// **A conic as `c + cos θ·A + sin θ·B`** (module docs): its centre, its
/// two conjugate semi-diameters, and its plane normal.
struct Conic {
    center: Point3<f64>,
    a: Vec3<f64>,
    b: Vec3<f64>,
    normal: Vec3<f64>,
    /// A circle's radius, which any seam direction in its plane names;
    /// `None` for an ellipse, whose seam is a principal direction.
    radius: Option<f64>,
}

impl Conic {
    /// The circle's or ellipse's centre form in its principal anomaly,
    /// along its principal directions: its own parameter on a circle and
    /// on an ellipse held at its centre, `θ₀` on from it on one held on
    /// its arc. `None` for any other curve.
    #[expect(
        clippy::disallowed_methods,
        reason = "a conic's centre frame, derived where an ellipse is held on its arc: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn of(curve: &Curve3<f64>) -> Option<Self> {
        match curve {
            Curve3::Circle(c) => {
                let (u, n, r) = (c.u_ref(), c.axis(), c.radius());
                Some(Self {
                    center: c.frame().origin(),
                    a: u * r,
                    b: n.cross(u) * r,
                    normal: n,
                    radius: Some(r),
                })
            }
            Curve3::Ellipse(e) => {
                let (u, n) = (e.plane_basis().0, e.axis());
                Some(Self {
                    center: e.frame().origin(),
                    a: u * e.semi_u(),
                    b: n.cross(u) * e.semi_v(),
                    normal: n,
                    radius: None,
                })
            }
            _ => None,
        }
    }

    /// The bound of the module docs on how far `printed` stands from this
    /// (built) conic, over the least of this conic's reparameterizations
    /// read; `NaN` where none is read (a printed seam normal to a built
    /// circle's plane).
    fn bound_from(&self, printed: &Self) -> f64 {
        let centre = norm_sup(&sub(pt(printed.center), pt(self.center)));
        let gap = |a: [Interval; 3], b: [Interval; 3]| {
            geom_core::interval::add_up(
                norm_sup(&sub(vc(printed.a), a)),
                norm_sup(&sub(vc(printed.b), b)),
            )
        };
        let pairs: Vec<([Interval; 3], [Interval; 3])> = match self.radius {
            Some(radius) => {
                let n = self.normal;
                let seam = printed.a - n * printed.a.dot(n);
                let Ok((u, _)) = seam.checked_direction() else {
                    return f64::NAN;
                };
                let turn = if printed.normal.dot(n) < 0.0 {
                    -1.0
                } else {
                    1.0
                };
                vec![(vc(u * radius), vc(n.cross(u) * (radius * turn)))]
            }
            None => {
                let (a, b) = (self.a, self.b);
                let mut pairs = Vec::with_capacity(10);
                for (x, y) in [(a, b), (b, a)] {
                    for sx in [1.0, -1.0] {
                        for sy in [1.0, -1.0] {
                            pairs.push((vc(x * sx), vc(y * sy)));
                        }
                    }
                }
                pairs.extend(
                    [1.0, -1.0]
                        .map(|sense| self.turned_to(printed, sense))
                        .into_iter()
                        .flatten(),
                );
                pairs
            }
        };
        let least = pairs
            .into_iter()
            .map(|(a, b)| gap(a, b))
            .fold(f64::INFINITY, geom_core::interval::min_bound);
        geom_core::interval::add_up(centre, least)
    }

    /// This conic's conjugate semi-diameters turned to come nearest
    /// `printed`'s in the least squares, `(c·A + s·B, σ(c·B − s·A))` for
    /// the `sense` `σ`. The turn is chosen in `f64` and normalized outward,
    /// so whichever turn it is, the pair encloses one of this conic's own.
    /// `None` where every turn in that sense is as near, as of a circle's
    /// against the other sense.
    fn turned_to(&self, printed: &Self, sense: f64) -> Option<([Interval; 3], [Interval; 3])> {
        let iv = Interval::point;
        let along = printed.a.dot(self.a) + sense * printed.b.dot(self.b);
        let across = printed.a.dot(self.b) - sense * printed.b.dot(self.a);
        let size = (iv(along).sqr() + iv(across).sqr()).sqrt();
        size.ends().filter(|size| size.lo() > 0.0)?;
        let (c, s) = (iv(along) / size, iv(across) / size);
        let (a, b) = (vc(self.a), vc(self.b));
        Some((
            [0, 1, 2].map(|i| c * a[i] + s * b[i]),
            [0, 1, 2].map(|i| iv(sense) * (c * b[i] - s * a[i])),
        ))
    }
}

/// Each arm's bound against the TRUE distance read densely off the
/// printed carrier (closed-form distance from each built locus): sound
/// everywhere, blind to nothing the trim holds, and tight where the
/// printed carrier lies on the built one.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::spline::KnotVector;

    fn spec(carrier: Curve3<f64>, (t0, t1): (f64, f64)) -> EdgeSpec {
        EdgeSpec {
            start: 1,
            end: 2,
            carrier,
            t0,
            t1,
            reversed: false,
            curve: None,
        }
    }

    /// The farthest of 4001 points of the printed trim from `truth`.
    fn dense(spec: &EdgeSpec, truth: impl Fn(Point3<f64>) -> f64) -> f64 {
        (0..=4000)
            .map(|k| f64::from(k) / 4000.0)
            .map(|f| truth(spec.carrier.eval(spec.t0 + (spec.t1 - spec.t0) * f)))
            .fold(0.0, f64::max)
    }

    /// Distance from the circle about `c` in the plane normal to unit `n`.
    fn off_circle(p: Point3<f64>, c: Point3<f64>, n: Vec3<f64>, r: f64) -> f64 {
        let d = p - c;
        let h = d.dot(n);
        let rho = (d - n * h).norm();
        h.hypot(rho - r)
    }

    /// Two cubic spans along the `y` axis, `[0, 1]` straight and `[1, 2]`
    /// bulging `off` along `x` with a shape that vanishes at the span's
    /// ends and middle (`3s(1 − s)(1 − 2s)`).
    fn bulging_line(off: f64) -> Curve3<f64> {
        let knots = KnotVector::clamped(
            vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0],
            3,
        )
        .unwrap();
        let y = |v: f64| Point3::new(0.0, v, 0.0);
        let control = vec![
            y(0.0),
            y(1.0 / 3.0),
            y(2.0 / 3.0),
            y(1.0),
            Point3::new(off, 4.0 / 3.0, 0.0),
            Point3::new(-off, 5.0 / 3.0, 0.0),
            y(2.0),
        ];
        Curve3::Nurbs(std::sync::Arc::new(
            NurbsCurve3::new(knots, control, vec![1.0; 7]).unwrap(),
        ))
    }

    #[test]
    fn a_spline_on_a_line_is_bounded_over_its_trim_alone() {
        let line = Curve3::line(Point3::new(0.0, 0.0, 0.0), geom_core::UnitVec3::exact_y());
        let truth = |p: Point3<f64>| p.x.hypot(p.z);
        let printed = bulging_line(1e-3);
        let straight = spec(printed.clone(), (0.0, 1.0));
        let whole = spec(printed, (0.0, 2.0));
        let on = closed_form(&straight, &line).unwrap();
        assert!(on <= 1e-15, "the straight span is on the line: {on:e}");
        let bound = closed_form(&whole, &line).unwrap();
        let true_sup = dense(&whole, truth);
        assert!(true_sup > 2.5e-4, "the bulge is there: {true_sup:e}");
        assert!(bound >= true_sup, "sound: {bound:e} < {true_sup:e}");
        assert!(bound <= 1e-3 * (1.0 + 1e-12), "the hull bound: {bound:e}");
    }

    #[test]
    fn a_spline_on_a_circle_is_bounded_over_its_trim_alone() {
        // Two rational quarter circles about z of radius 2, the second's
        // middle control pushed out by `push`.
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let push = 1e-4;
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 2.0], 2).unwrap();
        let control = vec![
            Point3::new(2.0, 0.0, 0.0),
            Point3::new(2.0, 2.0, 0.0),
            Point3::new(0.0, 2.0, 0.0),
            Point3::new(-2.0 - push, 2.0 + push, 0.0),
            Point3::new(-2.0, 0.0, 0.0),
        ];
        let printed = Curve3::Nurbs(std::sync::Arc::new(
            NurbsCurve3::new(knots, control, vec![1.0, w, 1.0, w, 1.0]).unwrap(),
        ));
        let (c, n) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let built = Curve3::circle(
            c,
            n,
            geom_core::Size::fixture(2.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let first = spec(printed.clone(), (0.0, 1.0));
        let on = closed_form(&first, &built).unwrap();
        assert!(on <= 1e-14, "the first quarter is on the circle: {on:e}");
        let whole = spec(printed, (0.0, 2.0));
        let bound = closed_form(&whole, &built).unwrap();
        let true_sup = dense(&whole, |p| off_circle(p, c, n, 2.0));
        assert!(true_sup > push / 4.0, "the push shows: {true_sup:e}");
        assert!(bound >= true_sup, "sound: {bound:e} < {true_sup:e}");
        assert!(
            bound <= 4.0 * true_sup,
            "and near it: {bound:e} vs {true_sup:e}"
        );
    }

    #[test]
    fn a_line_on_a_line_reads_its_trim_ends() {
        let built = Curve3::line(Point3::new(0.0, 0.0, 0.0), geom_core::UnitVec3::exact_x());
        let tilted = Curve3::line(
            Point3::new(0.0, 1e-6, 0.0),
            geom_core::UnitVec3::along(Vec3::new(1.0, 1e-6, 0.0)),
        );
        let printed = spec(tilted, (0.0, 3.0));
        let bound = closed_form(&printed, &built).unwrap();
        let true_sup = dense(&printed, |p| p.y.hypot(p.z));
        assert!(bound >= true_sup, "sound: {bound:e} < {true_sup:e}");
        assert!(
            bound <= true_sup * (1.0 + 1e-9),
            "tight: {bound:e} vs {true_sup:e}"
        );
    }

    /// Two statements of one nearly round ellipse, or of it and the circle
    /// it nearly is, name their axes apart, and are read by how far the
    /// curves stand apart and not by the turn between their axes.
    #[test]
    fn a_nearly_round_ellipse_is_read_by_its_locus_whatever_its_axes() {
        let (c, n) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let size = geom_core::Size::fixture;
        let ellipse =
            |gap: f64, axis, u| Curve3::ellipse(c, axis, size(2.0 + gap), size(2.0), u).unwrap();
        for gap in [1e-13, 1e-9, 1e-4] {
            for turn in [1e-5_f64, 0.3, 0.8, 2.0, -2.5] {
                for axis in [n, n * -1.0] {
                    let built = ellipse(gap, axis, Vec3::new(turn.cos(), turn.sin(), 0.0));
                    let x = Vec3::new(1.0, 0.0, 0.0);
                    for printed in [ellipse(gap, n, x), Curve3::circle(c, n, size(2.0), x)] {
                        let printed = spec(printed, (0.0, 3.0));
                        let bound = closed_form(&printed, &built).unwrap();
                        // The built ellipse's radius along an azimuth, to
                        // first order in `gap`.
                        let true_sup = dense(&printed, |p| {
                            let along = (p.y.atan2(p.x) - turn).cos();
                            (p.x.hypot(p.y) - (2.0 + gap * along.powi(2))).abs()
                        });
                        let slack = 1e-14 + gap * gap;
                        assert!(bound + slack >= true_sup, "{bound:e} < {true_sup:e}");
                        assert!(
                            bound <= 4.0 * gap + 1e-14,
                            "turned {turn}: {bound:e} at {gap:e} from round"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn an_arc_on_a_circle_is_read_over_its_trim_not_its_whole_turn() {
        // A printed circle of radius 1 + δ tangent inside the built unit
        // circle at angle 0, tilted by `tilt` about the x axis: over a
        // short arc about the tangency it stays near; over its whole turn
        // it does not.
        let (delta, tilt) = (1e-3_f64, 1e-4_f64);
        let n = Vec3::new(0.0, -tilt.sin(), tilt.cos());
        let printed_circle = Curve3::circle(
            Point3::new(-delta, 0.0, 0.0),
            n,
            geom_core::Size::fixture(1.0 + delta),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let (c, z) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let built = Curve3::circle(
            c,
            z,
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let truth = |p| off_circle(p, c, z, 1.0);
        for (trim, slack) in [((-0.01, 0.01), 4.0), ((0.5, 1.0), 1.5), ((0.0, 6.0), 1.5)] {
            let arc = spec(printed_circle.clone(), trim);
            let bound = closed_form(&arc, &built).unwrap();
            let true_sup = dense(&arc, truth);
            assert!(
                bound >= true_sup,
                "{trim:?}: sound: {bound:e} < {true_sup:e}"
            );
            assert!(
                bound <= slack * true_sup + 1e-15,
                "{trim:?}: near the truth: {bound:e} vs {true_sup:e}"
            );
        }
    }

    #[test]
    fn an_ellipse_on_its_twin_with_its_axes_swapped_reads_nothing_between() {
        let (c, z) = (Point3::new(1.0, 2.0, 3.0), Vec3::new(0.0, 0.0, 1.0));
        let (x, y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let built = Curve3::ellipse(
            c,
            z,
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0),
            x,
        )
        .unwrap();
        // The same locus, seam on the minor axis, wound the other way.
        let twin = Curve3::ellipse(
            c,
            -z,
            geom_core::Size::fixture(1.0),
            geom_core::Size::fixture(2.0),
            y,
        )
        .unwrap();
        let printed = spec(twin, (0.0, 6.0));
        let bound = closed_form(&printed, &built).unwrap();
        assert!(bound <= 1e-14, "one locus: {bound:e}");
        let fat = Curve3::ellipse(
            c,
            z,
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0 + 1e-5),
            x,
        )
        .unwrap();
        let printed = spec(fat, (0.0, 6.0));
        let bound = closed_form(&printed, &built).unwrap();
        assert!(bound >= 0.99e-5, "the fatter ellipse stands off: {bound:e}");
    }

    /// **Two splines on one basis stand apart by their controls at most**,
    /// a twin by nothing: the farthest pair here is half a metre, on a curve
    /// that no point of the other comes so far from. Splines whose knots or
    /// weights differ by a bit, and a trim past the domain, where the basis
    /// functions change sign, have no such form.
    #[test]
    fn splines_on_one_basis_are_read_by_their_controls_and_no_others() {
        let line = |top: f64, last: f64, weight: f64| {
            let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, last, last, last], 2).unwrap();
            let control = [(0.0, 0.0), (1.0, top), (2.0, 0.0)];
            let control = control.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec();
            NurbsCurve3::new(knots, control, vec![1.0, weight, 1.0]).unwrap()
        };
        let printed = line(0.0, 1.0, 1.0);
        let trim = (0.0, 1.0);
        let off = |other: &NurbsCurve3<f64>, trim| same_basis_gap(&printed, other, trim);
        assert_eq!(off(&printed.clone(), trim), Some(0.0));
        let gap = off(&line(0.5, 1.0, 1.0), trim).unwrap();
        assert!(
            (0.5..=0.5_f64.next_up().next_up()).contains(&gap),
            "{gap:e}"
        );
        assert!(off(&line(0.5, 1.0, 1.0), (0.2, 0.7)).is_some());
        assert_eq!(off(&line(0.0, 1.0_f64.next_up(), 1.0), trim), None);
        assert_eq!(off(&line(0.0, 1.0, 1.0_f64.next_up()), trim), None);
        for past in [(-0.1, 1.0), (0.0, 1.1), (0.7, 0.2), (f64::NAN, 1.0)] {
            assert_eq!(off(&line(0.5, 1.0, 1.0), past), None, "{past:?}");
        }
        let nurbs = |n: NurbsCurve3<f64>| Curve3::Nurbs(std::sync::Arc::new(n));
        let read = closed_form(
            &spec(nurbs(printed.clone()), trim),
            &nurbs(line(0.5, 1.0, 1.0)),
        );
        assert_eq!(read, Some(gap), "the certificate reads its pair by it");
        // The curves stand a quarter apart at most, half their controls'
        // distance: anywhere in the zero that decides with no search.
        let (edge, built) = (spec(nurbs(printed), trim), nurbs(line(0.5, 1.0, 1.0)));
        assert_eq!(printed_within(&edge, &built, 0.51).sup, gap);
        let searched = printed_within(&edge, &built, 0.3);
        assert!(searched.sup >= 0.25 && searched.sup <= 0.3, "{searched:?}");
    }

    /// The two rational quarter circles of radius 2 about `z`, the
    /// second's middle control pushed out by `push`.
    fn two_quarters(push: f64) -> Curve3<f64> {
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 2.0], 2).unwrap();
        let control = vec![
            Point3::new(2.0, 0.0, 0.0),
            Point3::new(2.0, 2.0, 0.0),
            Point3::new(0.0, 2.0, 0.0),
            Point3::new(-2.0 - push, 2.0 + push, 0.0),
            Point3::new(-2.0, 0.0, 0.0),
        ];
        Curve3::Nurbs(std::sync::Arc::new(
            NurbsCurve3::new(knots, control, vec![1.0, w, 1.0, w, 1.0]).unwrap(),
        ))
    }

    #[test]
    fn a_trim_off_the_knots_reads_exactly_the_pieces_it_holds() {
        let (c, n) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let circle = Curve3::circle(
            c,
            n,
            geom_core::Size::fixture(2.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let truth = |p| off_circle(p, c, n, 2.0);
        let printed = two_quarters(1e-4);
        // Inside the first span, off both its knots: on the circle.
        let inner = closed_form(&spec(printed.clone(), (0.2, 0.8)), &circle).unwrap();
        assert!(inner <= 1e-14, "a trim inside the clean span: {inner:e}");
        for trim in [(0.5, 1.5), (1.2, 1.8), (0.9, 1.05), (0.0, 1.5)] {
            let s = spec(printed.clone(), trim);
            let bound = closed_form(&s, &circle).unwrap();
            let true_sup = dense(&s, truth);
            assert!(
                bound >= true_sup,
                "{trim:?}: sound: {bound:e} < {true_sup:e}"
            );
            assert!(
                bound.is_finite() && bound <= 1e-3,
                "{trim:?}: read: {bound:e}"
            );
        }
        let line = Curve3::line(Point3::new(0.0, 0.0, 0.0), geom_core::UnitVec3::exact_y());
        let straight = bulging_line(1e-3);
        let inner = closed_form(&spec(straight.clone(), (0.2, 0.8)), &line).unwrap();
        assert!(inner <= 1e-15, "a trim inside the straight span: {inner:e}");
        for trim in [(0.5, 1.5), (1.1, 1.3)] {
            let s = spec(straight.clone(), trim);
            let bound = closed_form(&s, &line).unwrap();
            let true_sup = dense(&s, |p| p.x.hypot(p.z));
            assert!(
                bound >= true_sup,
                "{trim:?}: sound: {bound:e} < {true_sup:e}"
            );
        }
    }

    #[test]
    fn an_arc_reads_its_extremes_wherever_its_trim_holds_them() {
        // Off-centre along x: the far-side extreme of the distance from
        // the built centre is at θ = π, the near one at θ = 0 (and 2π).
        let tilt = 1e-3_f64;
        let n = Vec3::new(0.0, -tilt.sin(), tilt.cos());
        let printed = Curve3::circle(
            Point3::new(1e-4, 0.0, 0.0),
            n,
            geom_core::Size::fixture(1.0 + 3e-5),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let (c, z) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let built = Curve3::circle(
            c,
            z,
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let tau = core::f64::consts::TAU;
        use core::f64::consts::FRAC_PI_2;
        for trim in [
            (tau - 0.3, tau + 0.3),
            (-0.3, 0.3),
            (6.0, 8.0),
            (3.0, 3.3),
            (1.2, 2.0),
            (4.5, 4.9),
            (FRAC_PI_2 - 5e-8, FRAC_PI_2 + 5e-8),
            (0.1, tau + 0.05),
        ] {
            let s = spec(printed.clone(), trim);
            let bound = closed_form(&s, &built).unwrap();
            let true_sup = dense(&s, |p| off_circle(p, c, z, 1.0));
            assert!(
                bound >= true_sup,
                "{trim:?}: sound: {bound:e} < {true_sup:e}"
            );
            assert!(
                bound <= 2.0 * true_sup + 1e-12,
                "{trim:?}: near the truth: {bound:e} vs {true_sup:e}"
            );
        }
    }

    #[test]
    fn a_tilted_twin_of_the_built_circle_reads_its_height() {
        let tilt = 1e-4_f64;
        let n = Vec3::new(0.0, -tilt.sin(), tilt.cos());
        let printed = Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            n,
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let (c, z) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let built = Curve3::circle(
            c,
            z,
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let s = spec(printed, (1.0, 2.0));
        let bound = closed_form(&s, &built).unwrap();
        let true_sup = dense(&s, |p| off_circle(p, c, z, 1.0));
        assert!(true_sup > 0.8e-4, "the height shows: {true_sup:e}");
        assert!(bound >= true_sup, "sound: {bound:e} < {true_sup:e}");
    }

    #[test]
    fn a_conic_stood_off_its_twin_reads_the_centres_gap() {
        let z = Vec3::new(0.0, 0.0, 1.0);
        let x = Vec3::new(1.0, 0.0, 0.0);
        let built = Curve3::ellipse(
            Point3::new(0.0, 0.0, 0.0),
            z,
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0),
            x,
        )
        .unwrap();
        // Moved 1e-5 along the minor axis: the major vertices stand that
        // far off the built ellipse.
        let moved = Curve3::ellipse(
            Point3::new(0.0, 1e-5, 0.0),
            z,
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0),
            x,
        )
        .unwrap();
        let bound = closed_form(&spec(moved, (0.0, 6.0)), &built).unwrap();
        assert!(
            (0.99e-5..2e-5).contains(&bound),
            "the centres' gap: {bound:e}"
        );
    }
}
