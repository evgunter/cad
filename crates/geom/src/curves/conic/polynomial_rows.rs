//! The polynomial along a conic read against the conic's own points:
//! its value and jet against the reading formed from the point at `θ`,
//! its bound against that reading's distance, its half-angle
//! coefficients against its value, its range against its samples, on a
//! circle, a centre-held ellipse and a far ellipse held on its arc.

use geom_core::{Point3, UnitVec3, Vec3};

use super::super::{Conic, Ellipse, Frame};
use super::ConicPoly;
use crate::Curve3;

/// The three carriers: in-box conics at their centres, and an ellipse of
/// semi-axes `1e6` and `3e5` held at its arc, read beside the anchor.
fn carriers() -> [(Curve3<f64>, (f64, f64)); 3] {
    let (c, n) = (Point3::new(0.5, -1.0, 2.0), Vec3::new(2.0, 2.0, 1.0) / 3.0);
    let u = Vec3::new(1.0, -2.0, 2.0) / 3.0;
    [
        (
            Curve3::circle(c, n, geom_core::Size::fixture(0.7), u),
            (-3.0, 3.0),
        ),
        (
            Curve3::Ellipse(Ellipse::new(
                Frame::new(c, n, u),
                geom_core::Size::fixture(0.9),
                geom_core::Size::fixture(0.4),
            )),
            (-3.0, 3.0),
        ),
        (
            Curve3::Ellipse(Ellipse::anchored(
                Point3::new(1.3, -0.7, 0.4),
                Vec3::new(0.5522240050794545, 0.3110026418424273, 0.7735153553621528),
                Vec3::new(0.6816514125372342, -0.702621773621506, -0.20414209516648582),
                geom_core::Size::fixture(1e6),
                geom_core::Size::fixture(3e5),
            )),
            (-3e-6, 3e-6),
        ),
    ]
}

/// A sphere's centre and a wall's axis beside each carrier's arc at `θ = 0`.
fn beside(k: &dyn Conic<f64>) -> (Point3<f64>, UnitVec3<f64>) {
    let p = k.point_at(0.0);
    (
        p + Vec3::new(0.31, -0.22, 0.17),
        UnitVec3::squared(Vec3::new(0.2, 0.9, -0.4)),
    )
}

fn samples((t0, t1): (f64, f64)) -> impl Iterator<Item = f64> {
    (0..=16).map(move |k| t0 + (t1 - t0) * f64::from(k) / 16.0)
}

/// **The value and its bound hold the squared distance read off the
/// point.** Red if a coefficient is formed off the stored point, or the
/// bound read at the point is short of the value's distance from the
/// reading through the evaluator (itself charged its own rounding).
#[test]
fn a_squared_distance_is_the_points_own_within_its_bound() {
    for (carrier, span) in carriers() {
        let k = carrier.conic().unwrap();
        let (o, axis) = beside(&k);
        for wall in [None, Some(axis)] {
            let f = k.position().squared_distance(o, wall);
            for t in samples(span) {
                let d = k.point_at(t) - o;
                let d = match wall {
                    Some(w) => d - w.get() * w.get().dot(d),
                    None => d,
                };
                let direct = d.norm_squared();
                let got = f.value_at(t);
                // The evaluator's own point rounds at the stored point's
                // scale; its squared length is charged that.
                let point_err = 8.0 * f64::EPSILON * (k.speed_hi() * 2.0 + d.norm()) * d.norm();
                assert!(
                    (got.value - direct).abs() <= got.error + point_err + 1e-300,
                    "{carrier:?} θ {t:e}: {} against {direct} (bound {})",
                    got.value,
                    got.error
                );
                assert!(
                    got.error <= 1e-12 * (1.0 + direct),
                    "{carrier:?} θ {t:e}: the bound {} is not read at the point",
                    got.error
                );
            }
        }
    }
}

/// **The jet is the value's derivatives.** Red if a derivative is
/// signed or scaled wrong: each is checked against a central difference
/// of the one below it.
#[test]
fn the_jet_is_the_values_derivatives() {
    for (carrier, _) in carriers().into_iter().take(2) {
        let k = carrier.conic().unwrap();
        let (o, axis) = beside(&k);
        let r = k.position().height(o, axis.get());
        let f = k.position().squared_distance(o, Some(axis));
        let g = f.product(&r).sum(&f.square());
        for t in [-2.0, 0.3, 1.7] {
            let h = 1e-5;
            let (lo, at, hi) = (g.jet_at(t - h), g.jet_at(t), g.jet_at(t + h));
            for n in 0..3 {
                let diff = (hi[n].value - lo[n].value) / (2.0 * h);
                let scale = 1.0 + at[n + 1].value.abs();
                assert!(
                    (diff - at[n + 1].value).abs() <= 1e-6 * scale,
                    "{carrier:?} θ {t}: derivative {} reads {} against {diff}",
                    n + 1,
                    at[n + 1].value
                );
            }
        }
    }
}

/// **The half-angle coefficients are the polynomial about the anchor.**
/// Red if a coefficient is formed about another point than the one
/// named: `Σ aₖ tᵏ / (1 + t²)ⁿ` is checked against the value at
/// `anchor + 2·atan t`.
#[test]
fn the_half_angle_coefficients_are_the_value_about_the_anchor() {
    for (carrier, span) in carriers() {
        let k = carrier.conic().unwrap();
        let (o, axis) = beside(&k);
        let f = k.position().squared_distance(o, Some(axis));
        let g = f.square();
        for poly in [f, g] {
            let anchor = 0.5 * (span.0 + span.1) + 0.1 * (span.1 - span.0);
            let a = poly.half_angle_about(anchor);
            let n = i32::from(poly.degree());
            for t in [-0.7, -1e-3, 0.0, 2e-4, 0.4] {
                let lifted = a.iter().rev().fold(0.0, |acc, c| acc * t + c);
                let want = poly.value_at(anchor + 2.0 * f64::atan(t));
                let got = lifted / (1.0 + t * t).powi(n);
                assert!(
                    (got - want.value).abs() <= 4.0 * want.error + 1e-12 * poly.sup(),
                    "{carrier:?} t {t}: {got} against {}",
                    want.value
                );
            }
        }
    }
}

/// **A range over a window holds the samples, and the fourth bound over
/// the window holds the exact fourth derivative sampled in it.** Red if
/// the Taylor spread is short, or the window's bound falls short of the
/// exact one.
#[test]
fn a_range_holds_the_window() {
    for (carrier, span) in carriers() {
        let k = carrier.conic().unwrap();
        let (o, axis) = beside(&k);
        let f: ConicPoly<f64> = k.position().squared_distance(o, Some(axis)).square();
        let (lo, hi) = f.range_over(span);
        for t in samples(span) {
            let v = f.value_at(t);
            assert!(
                lo <= v.value - v.error && v.value + v.error <= hi,
                "{carrier:?} θ {t:e}: {} outside [{lo}, {hi}]",
                v.value
            );
        }
        let fourth = f.fourth_over(span);
        let e = QPoly::values_of(&f);
        for t in samples(span) {
            let ex = e.jet(t)[4].abs();
            assert!(
                ex <= q(fourth),
                "{carrier:?} θ {t:e}: |F⁗| ≤ {:e} past the window's {fourth:e}",
                ex.magnitude_above()
            );
        }
    }
}

/// **The position's point is the ellipse's evaluator's, bit for bit.**
#[test]
fn the_positions_point_is_the_evaluators() {
    for (carrier, span) in carriers().into_iter().skip(1) {
        let k = carrier.conic().unwrap();
        for t in samples(span) {
            let (p, q) = (k.position().point_at(t), k.point_at(t));
            assert_eq!(
                (p.x.to_bits(), p.y.to_bits(), p.z.to_bits()),
                (q.x.to_bits(), q.y.to_bits(), q.z.to_bits()),
                "{carrier:?} θ {t:e}"
            );
        }
    }
}

/// **A height's bound holds of the stated curve on an admitted skewed
/// frame.** Circles of radius `1e2`, `1e6` and `1e9` on frames whose seam
/// leans `0` to `32u` toward the axis, each admitted as stated
/// (`Frame::admitted`; a lean past `28u` may be refused): the square
/// frame's pair differs from the stated curve's by `a·(u·â)(â·n)`, about
/// `6e-9` m along the axis at `28u` and `1e6`. At each sampled angle the
/// height's value lies within its bound of the stated point's height,
/// enclosed at `Interval` with the scalar's own `(cos θ, sin θ)` read as
/// exact. Red where the pair is read off the square frame uncharged.
#[test]
fn a_heights_bound_holds_on_an_admitted_skewed_frame() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real};
    let u = f64::EPSILON / 2.0;
    for (lean, radius) in [0.0, 8.0, 20.0, 28.0, 32.0]
        .into_iter()
        .flat_map(|lean| [1e2, 1e6, 1e9].map(|r| (lean, r)))
    {
        let seam = Vec3::new(1.0, 0.0, lean * u);
        let Some(frame) = Frame::admitted(Point3::new(3.0, -2.0, 1.0), Vec3::unit_z(), seam) else {
            assert!(lean > 28.0, "a lean of {lean}u is admitted");
            continue;
        };
        let circle = super::super::Circle::new(frame, geom_core::Size::fixture(radius));
        let o = Point3::new(1.0, 1.0, -0.5);
        for n in [Vec3::unit_z(), Vec3::new(0.3, 0.1, 1.0).normalize()] {
            let h = circle.height_along(o, n);
            let i = Interval::from_f64;
            let iv = |v: Vec3<f64>| [i(v.x), i(v.y), i(v.z)];
            let (s, uu, vv, nn, oo) = (
                iv(frame.origin() - Point3::origin()),
                iv(frame.u_ref()),
                iv(frame.v_ref()),
                iv(n),
                iv(o - Point3::origin()),
            );
            for k in 0..16 {
                let t = f64::from(k) * 0.39;
                let (sin, cos) = Real::sin_cos(t);
                let stated = (0..3).fold(i(0.0), |acc, j| {
                    let p = s[j] + uu[j] * i(radius * cos) + vv[j] * i(radius * sin);
                    acc + (p - oo[j]) * nn[j]
                });
                let got = h.value_at(t);
                let mid = 0.5 * (stated.lo() + stated.hi());
                let reach = 0.5 * (stated.hi() - stated.lo());
                assert!(
                    (got.value - mid).abs() <= got.error + reach,
                    "lean {lean}u, n {n:?}, θ {t}: {} is {:e} from the stated {mid}, bound {:e}",
                    got.value,
                    (got.value - mid).abs(),
                    got.error
                );
            }
        }
    }
}

/// **The whole-turn range charges one evaluation's rounding, not two.**
/// Its ends stand exactly [`ConicPoly::noise`] past the constant plus or
/// less the harmonics' amplitudes, on each carrier's squared distance and
/// on its square; and they hold the exact polynomial at every sampled
/// angle. Red where the expansion's rounding is charged again beside the
/// noise, which already holds it.
#[test]
fn the_whole_turn_range_charges_its_rounding_once() {
    for (carrier, _) in carriers() {
        let k = carrier.conic().unwrap();
        let (o, axis) = beside(&k);
        let f = k.position().squared_distance(o, Some(axis));
        for poly in [f, f.square()] {
            let (c0, amp) = poly.amplitudes();
            let swing: f64 = amp.iter().sum();
            let (lo, hi) = poly.range_over_turn();
            let noise = poly.noise();
            let past = (hi - (c0 + swing)).max((c0 - swing) - lo);
            assert!(
                past <= noise * (1.0 + 1e-9) + 4.0 * f64::EPSILON * (c0.abs() + swing),
                "{carrier:?}: the range stands {past:e} past its harmonics, the noise {noise:e}"
            );
            let exact = QPoly::values_of(&poly);
            for t in turn(32) {
                let at = exact.jet(t).swap_remove(0);
                assert!(
                    q(lo) <= at && at <= q(hi),
                    "{carrier:?} θ {t}: the exact {:e} outside [{lo:e}, {hi:e}]",
                    at.bounds().1
                );
            }
        }
    }
}

/// **A height's extent over a window holds the stated points' heights
/// within its bound**: on each carrier, along a tilted direction, every
/// sampled point's height, read at `Interval` from the stated numbers,
/// lies inside the bounded extent, and each end's bound is at least one
/// rounding of the end itself. Red where the ends carry no bound.
#[test]
fn a_heights_extent_holds_its_window_within_its_bound() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real};
    for (carrier, span) in carriers() {
        let k = carrier.conic().unwrap();
        let n = Vec3::new(0.3, 0.1, 1.0).normalize();
        let o = k.point_at(0.0) + Vec3::new(0.2, -0.1, 0.05);
        let h = k.height_along(o, n);
        let window = crate::curves::boxes::ArcWindow::new(span.0, span.1);
        let (lo, hi) = h.extent_rounded(&window);
        for end in [lo, hi] {
            assert!(
                end.error >= 0.5 * f64::EPSILON * end.value.abs(),
                "{carrier:?}: an end {end:?} carries less than its own rounding"
            );
        }
        let ci = carrier.fixture_at(geom_core::lift::Stated(Interval::from_f64));
        let i = Interval::from_f64;
        for t in samples(span) {
            let p = ci.eval(i(t));
            let height =
                (p.x - i(o.x)) * i(n.x) + (p.y - i(o.y)) * i(n.y) + (p.z - i(o.z)) * i(n.z);
            assert!(
                lo.lower_end() <= height.hi() && height.lo() <= hi.upper_end(),
                "{carrier:?} θ {t:e}: {height:?} outside [{:?}, {:?}]",
                lo,
                hi
            );
        }
    }
}

// ---------------------------------------------------------------------
// The exact oracle: dyadic rationals (every `f64` is one, and so is every
// sum and product of them), and the sine and cosine of an `f64` angle
// itself to `2⁻¹⁶⁰` (a Taylor series in fixed point), so every row below
// measures a reading's distance from the exact polynomial at the exact
// angle, the evaluation's sines and cosines included.

use geom_core::exact::{Dyadic, dot, scale};
use num_bigint::BigInt;

use super::super::Held;
use super::{MAX_DEGREE, Position, monomials};

/// An exact dyadic.
type Q = Dyadic;

use geom_core::test_support::exact as q;

fn q0() -> Q {
    q(0.0)
}

/// The fixed point's fraction bits.
const FIX: i64 = 160;

/// `(sin θ, cos θ)` of the `f64` `theta` itself, within `2⁻¹⁵⁰`.
fn sin_cos_q(theta: f64) -> (Q, Q) {
    let t = q(theta);
    let (tm, te) = t.parts();
    let x = if te + FIX >= 0 {
        tm << usize::try_from(te + FIX).unwrap()
    } else {
        tm >> usize::try_from(-(te + FIX)).unwrap()
    };
    let (mut sin, mut cos) = (BigInt::from(0), BigInt::from(0));
    let mut term = BigInt::from(1) << usize::try_from(FIX).unwrap();
    let mut k = 0_u32;
    while term != BigInt::from(0) {
        match k % 4 {
            0 => cos += &term,
            1 => sin += &term,
            2 => cos -= &term,
            _ => sin -= &term,
        }
        k += 1;
        term = ((term * &x) >> usize::try_from(FIX).unwrap()) / BigInt::from(k);
    }
    (Q::from_parts(sin, -FIX), Q::from_parts(cos, -FIX))
}

/// A polynomial along a conic in exact dyadics: coefficients `[i][j]`
/// and the placement's phase (`(0, 0)` about a centre).
#[derive(Clone)]
struct QPoly {
    c: Vec<Vec<Q>>,
    degree: u8,
    phase: (Q, Q),
}

fn phase_of(held: Held<f64>) -> (Q, Q) {
    match held {
        Held::Centre => (q0(), q0()),
        Held::Arc { phase } => (q(phase.0), q(phase.1)),
    }
}

impl QPoly {
    fn zero(held: Held<f64>, degree: u8) -> Self {
        Self {
            c: vec![vec![q0(); MAX_DEGREE + 1]; MAX_DEGREE + 1],
            degree,
            phase: phase_of(held),
        }
    }

    /// The polynomial whose coefficients are `p`'s values, exactly.
    fn values_of(p: &ConicPoly<f64>) -> Self {
        let mut out = Self::zero(p.held, p.degree);
        for (i, j) in monomials(p.degree) {
            out.c[i][j] = q(p.c[i][j].value);
        }
        out
    }

    fn difference(&self, o: &Self) -> Self {
        let mut out = self.clone();
        out.degree = self.degree.max(o.degree);
        for (i, j) in monomials(out.degree) {
            out.c[i][j] = self.c[i][j].minus(&o.c[i][j]);
        }
        out
    }

    fn square(&self) -> Self {
        let mut out = self.clone();
        out.degree = 2 * self.degree;
        out.c = vec![vec![q0(); MAX_DEGREE + 1]; MAX_DEGREE + 1];
        for (i, j) in monomials(self.degree) {
            for (k, l) in monomials(self.degree) {
                out.c[i + k][j + l] = out.c[i + k][j + l].plus(&self.c[i][j].times(&self.c[k][l]));
            }
        }
        out
    }

    /// `[F, F′, F″, F‴, F⁗]` at the exact `theta`.
    fn jet(&self, theta: f64) -> Vec<Q> {
        let (s, c) = sin_cos_q(theta);
        let neg = |x: &Q| q0().minus(x);
        let kj = vec![
            c.minus(&self.phase.0),
            neg(&s),
            neg(&c),
            s.clone(),
            c.clone(),
        ];
        let sj = vec![
            s.minus(&self.phase.1),
            c.clone(),
            neg(&s),
            neg(&c),
            s.clone(),
        ];
        let binom =
            |n: usize, k: usize| (0..k).fold(1.0, |acc, m| acc * (n - m) as f64 / (m + 1) as f64);
        let mul = |f: &[Q], g: &[Q]| -> Vec<Q> {
            (0..5)
                .map(|n| {
                    (0..=n).fold(q0(), |acc, k| {
                        acc.plus(&q(binom(n, k)).times(&f[k]).times(&g[n - k]))
                    })
                })
                .collect()
        };
        let one = vec![q(1.0), q0(), q0(), q0(), q0()];
        let mut kp = vec![one.clone()];
        let mut sp = vec![one];
        for i in 1..=usize::from(self.degree) {
            kp.push(mul(&kp[i - 1], &kj));
            sp.push(mul(&sp[i - 1], &sj));
        }
        let mut f = vec![q0(); 5];
        for (i, j) in monomials(self.degree) {
            let m = mul(&kp[i], &sp[j]);
            for (fk, mk) in f.iter_mut().zip(&m) {
                *fk = fk.plus(&self.c[i][j].times(mk));
            }
        }
        f
    }
}

fn qv(v: Vec3<f64>) -> [Q; 3] {
    [q(v.x), q(v.y), q(v.z)]
}

/// The exact height polynomial of the curve a position's stored numbers
/// state.
fn stated_height(p: &Position<f64>, o: Point3<f64>, n: Vec3<f64>) -> QPoly {
    let n = qv(n);
    let d = [
        q(p.at.x).minus(&q(o.x)),
        q(p.at.y).minus(&q(o.y)),
        q(p.at.z).minus(&q(o.z)),
    ];
    let mut out = QPoly::zero(p.form(), 1);
    out.c[0][0] = dot(&d, &n);
    let (pu, pv) = stated_turn(
        p,
        (
            q(p.semi.0).times(&dot(&qv(p.u), &n)),
            q(p.semi.1).times(&dot(&qv(p.v), &n)),
        ),
    );
    out.c[1][0] = pu;
    out.c[0][1] = pv;
    out
}

/// The principal pair `(x, y)` turned, exactly, into the polynomial's
/// form: along the anchor's conjugate pair about an anchor
/// (`x·c₀ + y·s₀`, `y·c₀ − x·s₀`), itself about a centre.
fn stated_turn(p: &Position<f64>, (x, y): (Q, Q)) -> (Q, Q) {
    match p.held {
        Held::Centre => (x, y),
        Held::Arc { phase: (c0, s0) } => {
            let (c0, s0) = (q(c0), q(s0));
            (
                x.times(&c0).plus(&y.times(&s0)),
                y.times(&c0).minus(&x.times(&s0)),
            )
        }
    }
}

/// The exact squared distance polynomial (from `o`, or from the axis
/// through `o` along `w`) of the curve a position's stored numbers state.
fn stated_squared_distance(p: &Position<f64>, o: Point3<f64>, w: Option<UnitVec3<f64>>) -> QPoly {
    let perp = |x: [Q; 3]| -> [Q; 3] {
        match w {
            Some(w) => {
                let w = qv(w.get());
                let along = dot(&w, &x);
                [0, 1, 2].map(|i| x[i].minus(&w[i].times(&along)))
            }
            None => x,
        }
    };
    let e = perp([
        q(p.at.x).minus(&q(o.x)),
        q(p.at.y).minus(&q(o.y)),
        q(p.at.z).minus(&q(o.z)),
    ]);
    let (up, vp) = {
        let (up, vp) = (
            scale(&perp(qv(p.u)), &q(p.semi.0)),
            scale(&perp(qv(p.v)), &q(p.semi.1)),
        );
        let turned: [(Q, Q); 3] =
            core::array::from_fn(|i| stated_turn(p, (up[i].clone(), vp[i].clone())));
        (
            [0, 1, 2].map(|i| turned[i].0.clone()),
            [0, 1, 2].map(|i| turned[i].1.clone()),
        )
    };
    let two = q(2.0);
    let mut out = QPoly::zero(p.form(), 2);
    out.c[0][0] = dot(&e, &e);
    out.c[1][0] = two.times(&dot(&e, &up));
    out.c[0][1] = two.times(&dot(&e, &vp));
    out.c[2][0] = dot(&up, &up);
    out.c[1][1] = two.times(&dot(&up, &vp));
    out.c[0][2] = dot(&vp, &vp);
    out
}

/// `|x − exact| ≤ bound`, decided exactly.
fn within(x: f64, exact: &Q, bound: f64) -> bool {
    let d = q(x).minus(exact);
    d <= q(bound) && q(-bound) <= d
}

/// `|x − exact|`, read back to `f64` for a measured margin.
fn distance(x: f64, exact: &Q) -> f64 {
    q(x).minus(exact).magnitude_above()
}

fn turn(n: u32) -> impl Iterator<Item = f64> {
    (0..n)
        .map(move |k| -core::f64::consts::PI + core::f64::consts::TAU * f64::from(k) / f64::from(n))
}

/// A polynomial with its coefficients taken exactly at the values given,
/// each with no bound: what a row reads where only the evaluation rounds.
fn stated_exactly(held: Held<f64>, terms: &[((usize, usize), f64)]) -> ConicPoly<f64> {
    let mut p = ConicPoly::zero(held);
    for &((i, j), v) in terms {
        p.c[i][j] = geom_core::Rounded::exact(v);
        p.mag[i][j] = v.abs();
        p.degree = p.degree.max(u8::try_from(i + j).unwrap());
    }
    p
}

/// **A circle's squared distance from one far point less that from
/// another beside it**, with its exact polynomial: its coefficients'
/// formation (each far squared distance rounded at `10⁶ m²`) is
/// past anything their values, about `2`, charge, so a reading that
/// drops a coefficient's bound misses the exact one.
fn far_difference() -> (ConicPoly<f64>, QPoly) {
    let frame = Frame::new(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(2.0, 2.0, 1.0),
        Vec3::new(1.0, -2.0, 2.0),
    );
    let pos = super::super::Circle::new(frame, geom_core::Size::fixture(1.0)).position();
    let o1 = Point3::new(1000.1, -700.3, 300.7);
    let o2 = o1 + Vec3::new(1e-3, 2e-3, -1e-3);
    let f = pos
        .squared_distance(o1, None)
        .difference(&pos.squared_distance(o2, None));
    let exact = stated_squared_distance(&pos, o1, None)
        .difference(&stated_squared_distance(&pos, o2, None));
    (f, exact)
}

/// The angles a whole-turn row reads: a grid, and the first harmonic's
/// crest and trough.
fn turn_and_crests(p: &ConicPoly<f64>) -> Vec<f64> {
    let (cos, sin) = (p.c[1][0].value, p.c[0][1].value);
    let crest = geom_core::Real::atan2(sin, cos);
    turn(32)
        .chain([crest, crest + core::f64::consts::PI])
        .collect()
}

/// **The value, the jet and the whole-turn meter hold the exact
/// polynomial where the coefficients' formation dominates**, and each
/// reading needs the charge it carries. On [`far_difference`] and its
/// square: every jet entry within its bound of the exact one; the noise
/// past every value's exact distance, which itself stands past what the
/// values alone would charge (red where the noise drops the
/// coefficients' bounds, or a product drops its factors'); the whole-turn
/// range holding the exact value at the crest and trough, which on the
/// difference the harmonics' own `c₀ ± ΣAₖ` misses (red where the range
/// drops its slack); a zero-width window's range holding the exact value (red where
/// it is not widened by the value's bound).
#[test]
fn readings_hold_the_exact_polynomial_where_formation_dominates() {
    let (f, exact) = far_difference();
    for (what, p, e) in [
        ("difference", f, exact.clone()),
        ("square", f.square(), exact.square()),
    ] {
        let noise = p.noise();
        let (lo, hi) = p.range_over_turn();
        let (c0, amp) = p.amplitudes();
        let swing: f64 = amp.iter().sum();
        let values = monomials(p.degree).fold(0.0, |acc, (i, j)| acc + p.c[i][j].value.abs());
        let (mut worst, mut outside) = (0.0_f64, false);
        for t in turn_and_crests(&f) {
            let (jet, ex) = (p.jet_at(t), e.jet(t));
            for k in 0..4 {
                assert!(
                    within(jet[k].value, &ex[k], jet[k].error),
                    "{what} θ {t}: F{k} {} is {:e} from the exact, bound {:e}",
                    jet[k].value,
                    distance(jet[k].value, &ex[k]),
                    jet[k].error
                );
            }
            worst = worst.max(distance(jet[0].value, &ex[0]));
            assert!(
                within(jet[0].value, &ex[0], noise),
                "{what} θ {t}: the value stands {:e} from the exact, past the noise {noise:e}",
                distance(jet[0].value, &ex[0])
            );
            assert!(
                q(lo) <= ex[0] && ex[0] <= q(hi),
                "{what} θ {t}: the exact {:?} outside [{lo}, {hi}]",
                ex[0].bounds()
            );
            outside |= ex[0] < q(c0 - swing) || ex[0] > q(c0 + swing);
            let (wlo, whi) = p.range_over((t, t));
            assert!(
                q(wlo).minus(&ex[0]).cmp(&q(0.0)).is_le()
                    && q(whi).minus(&ex[0]).cmp(&q(0.0)).is_ge(),
                "{what} θ {t}: the exact value outside the window's [{wlo}, {whi}]"
            );
        }
        assert!(
            worst > 64.0 * geom_core::running::rounding_charge(values),
            "{what}: the formation reaches past the values' own charge ({worst:e})"
        );
        if what == "difference" {
            assert!(
                outside,
                "{what}: some exact value lies past the harmonics' own extremes"
            );
        }
    }
}

/// **The noise and the jet charge the evaluation itself**, where the
/// coefficients are exact: `3κ² + 3σ² − 3` about a centre is zero at
/// every exact angle, so each computed value's distance from zero is
/// the evaluation's own rounding, sines and cosines included. Red where
/// the noise drops the evaluation's charge.
#[test]
fn the_noise_charges_the_evaluation_where_the_coefficients_are_exact() {
    let p = stated_exactly(
        Held::Centre,
        &[((0, 0), -3.0), ((2, 0), 3.0), ((0, 2), 3.0)],
    );
    let (noise, mut reached) = (p.noise(), 0.0_f64);
    for t in turn(64) {
        let v = p.value_at(t);
        let ex = QPoly::values_of(&p).jet(t);
        assert!(
            within(v.value, &ex[0], noise),
            "θ {t}: {} past the noise {noise:e}",
            v.value
        );
        assert!(
            within(v.value, &ex[0], v.error),
            "θ {t}: {} past its bound {:e}",
            v.value,
            v.error
        );
        reached = reached.max(distance(v.value, &ex[0]));
    }
    assert!(reached > 0.0, "some evaluation rounds");
}

/// **The jet charges each sine and cosine an ulp.** `10⁹·σ` about an
/// anchor at phase `(0, 1)`, its coefficient exact, read beside the
/// anchor: `σ = sin θ − 1` is the sine's rounding there, absolute, so the
/// value stands about `10⁹·u` from the exact one. Red where the jet
/// takes the sine as exact.
#[test]
fn the_jet_charges_its_sines_rounding() {
    let p = stated_exactly(Held::Arc { phase: (0.0, 1.0) }, &[((0, 1), 1e9)]);
    let mut reached = 0.0_f64;
    for d in [1e-3, -2e-4, 3e-5, 0.1, -0.7] {
        let t = core::f64::consts::FRAC_PI_2 + d;
        let (jet, ex) = (p.jet_at(t), QPoly::values_of(&p).jet(t));
        for k in 0..4 {
            assert!(
                within(jet[k].value, &ex[k], jet[k].error),
                "θ π/2 + {d}: F{k} {:e} from the exact, bound {:e}",
                distance(jet[k].value, &ex[k]),
                jet[k].error
            );
        }
        reached = reached.max(distance(jet[0].value, &ex[0]));
    }
    assert!(
        reached > 1e-9,
        "a sine's rounding reaches the value ({reached:e})"
    );
    // `κ² − σ²` about a centre, where its derivatives cancel (`F″ =
    // 4(σ² − κ²)` near `π/4`): the sines' own rounding is all of `F″`'s.
    let p = stated_exactly(Held::Centre, &[((2, 0), 1.0), ((0, 2), -1.0)]);
    for i in 0..256 {
        let t = core::f64::consts::FRAC_PI_4 + f64::from(i - 128) * 1e-4;
        let (jet, ex) = (p.jet_at(t), QPoly::values_of(&p).jet(t));
        for k in 0..4 {
            assert!(
                within(jet[k].value, &ex[k], jet[k].error),
                "κ² − σ², θ {t}: F{k} {:e} from the exact, bound {:e}",
                distance(jet[k].value, &ex[k]),
                jet[k].error
            );
        }
    }
}

/// **A height along a conic's own axis**, its pair `(a·(u·n), b·(v·n))`
/// differences of terms each off by `u`: a centre-held ellipse of
/// semi-axes `3e5` and `2e5` on a frame minted square to its rounding,
/// read from its stored point along its stored axis, so the constant is
/// exactly zero and the pair is the frame's own rounding, which the
/// computed dots read otherwise than the exact ones.
fn along_its_axis(seam: Vec3<f64>) -> (ConicPoly<f64>, QPoly, Position<f64>) {
    let frame = Frame::new(Point3::new(3.0, -2.0, 1.0), Vec3::new(0.3, -0.7, 0.9), seam);
    let pos = Ellipse::new(
        frame,
        geom_core::Size::fixture(3e5),
        geom_core::Size::fixture(2e5),
    )
    .position();
    let n = frame.axis();
    (pos.height(pos.at, n), stated_height(&pos, pos.at, n), pos)
}

/// The seam of [`along_its_axis`] whose exact `v·n` stands past the
/// computed one, so a bound read off the values alone falls short.
fn short_seam() -> (ConicPoly<f64>, QPoly) {
    let seams = (0..64).map(|k| Vec3::new(1.0, 0.1 * f64::from(k), -0.3));
    for seam in seams {
        let (h, e, _) = along_its_axis(seam);
        let gap = e.c[0][1].magnitude_above() - h.c[1][0].value.hypot(h.c[0][1].value);
        if gap > 4.0 * f64::EPSILON * 2e5 * 1e-3 && e.c[1][0].magnitude_above() < 1e-9 {
            return (h, e);
        }
    }
    panic!("no seam of the 64 reads its exact pair past the computed one");
}

/// **A height's pair, its windowed and whole-turn derivative bounds and
/// its extremes carry the pair's own rounding.** On [`short_seam`]: at
/// `θ = π/2` the value is the pair's second coefficient, whose exact
/// value lies past its computed one, so the jet's bound (red where the
/// pair goes uncharged), `F′`'s bound over a window at `0` and over the
/// turn (red where the majorant reads values alone, or the whole-turn
/// bound drops its slack) and the extremes' bounds (red where they carry
/// none) each hold the exact reading, which stands past the values'.
#[test]
fn a_heights_pair_bounds_hold_where_its_dots_cancel() {
    let (h, e) = short_seam();
    let t = core::f64::consts::FRAC_PI_2;
    let (jet, ex) = (h.jet_at(t), e.jet(t));
    assert!(
        within(jet[0].value, &ex[0], jet[0].error),
        "the value {:e} from the exact, bound {:e}",
        distance(jet[0].value, &ex[0]),
        jet[0].error
    );
    let slope = e.jet(0.0)[1].magnitude_above();
    let past = |x: f64| q(x).minus(&q(slope)).cmp(&q(0.0)).is_ge();
    let tiny = 1e-30;
    assert!(
        slope > h.c[1][0].value.hypot(h.c[0][1].value),
        "the exact slope at 0 ({slope:e}) stands past the values' amplitude"
    );
    assert!(
        past(h.derivative_over(1, (-tiny, tiny))),
        "F′ over a window at 0"
    );
    assert!(past(h.derivative_bound(1)), "F′ over the turn");
    let (lo, hi) = h.extremes_rounded();
    let p = e.c[1][0]
        .times(&e.c[1][0])
        .plus(&e.c[0][1].times(&e.c[0][1]));
    let c0 = &e.c[0][0];
    // About a centre the extremes are `c₀ ∓ √P`, so each end's bracket,
    // less or from `c₀`, brackets `√P`.
    let ends = [
        (
            hi,
            q(hi.value).minus(&q(hi.error)).minus(c0),
            q(hi.value).plus(&q(hi.error)).minus(c0),
            q(hi.value).minus(c0),
        ),
        (
            lo,
            c0.minus(&q(lo.value).plus(&q(lo.error))),
            c0.minus(&q(lo.value).minus(&q(lo.error))),
            c0.minus(&q(lo.value)),
        ),
    ];
    for (end, below, above, at) in ends {
        assert!(
            brackets_root(&below, &above, &p),
            "an extreme {end:?} misses the exact √P = {:e}",
            p.magnitude_above().sqrt()
        );
        assert!(
            at.times(&at).minus(&p).cmp(&q(0.0)).is_ne(),
            "the extreme {end:?} is off the exact one"
        );
    }
}

/// `a ≤ √p ≤ b`, decided exactly.
fn brackets_root(a: &Q, b: &Q, p: &Q) -> bool {
    (a.cmp(&q(0.0)).is_le() || a.times(a).minus(p).cmp(&q(0.0)).is_le())
        && b.cmp(&q(0.0)).is_ge()
        && b.times(b).minus(p).cmp(&q(0.0)).is_ge()
}

/// The four exact unit phases an anchor is held at.
const PHASES: [(f64, f64); 4] = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];

/// An ellipse of semi-axes `a` and `0.3a` held at its arc at `phase`, on
/// an axis-aligned frame at a far stored point.
fn held_at(a: f64, phase: (f64, f64)) -> Position<f64> {
    Position::new(
        Point3::new(7.0e5, -3.0e5, 2.0e5),
        (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()),
        (a, 0.3 * a),
        Held::Arc { phase },
    )
}

/// **The half-angle constant is the evaluator's own offset at the
/// anchor**: `a₀ = F(anchor)` read with `κ(anchor)`, `σ(anchor)` as the
/// evaluator forms them, to the rounding of the terms at those offsets,
/// not at the semi-axes' size. A height (along `0.6x + 0.8z`) and a
/// squared distance from a point beside the stored point, on ellipses
/// of `a = 1e4` to `1e9` held at each of the four phases, anchors a few
/// milliradians and less beside the stored point. Red where the
/// constant is re-based (`(cos a − k_c, sin a − k_s)`, off by `u` of the
/// phase, absolute).
#[test]
fn the_half_angle_constant_is_the_evaluators_offset_at_the_anchor() {
    let u = geom_core::UNIT_ROUNDOFF;
    for a in [1e4, 1e6, 1e8, 1e9] {
        for phase in PHASES {
            let pos = held_at(a, phase);
            let o = pos.at + Vec3::new(0.31, -0.22, 0.17);
            let theta0 = geom_core::Real::atan2(phase.1, phase.0);
            for f in [
                pos.height(pos.at, Vec3::new(0.6, 0.0, 0.8)),
                pos.squared_distance(o, None),
            ] {
                for d in [3e-3, -2e-4, 7e-6] {
                    let anchor = theta0 + d;
                    let (k, s) = super::kappa_sigma(f.held, anchor);
                    let terms = monomials(f.degree).fold(0.0, |acc, (i, j)| {
                        acc + (f.c[i][j].value * k.powi(i as i32) * s.powi(j as i32)).abs()
                    });
                    let (got, want) = (f.half_angle_about(anchor)[0], f.value_at(anchor).value);
                    assert!(
                        (got - want).abs() <= 8.0 * u * terms,
                        "a {a:e}, phase {phase:?}, anchor θ₀ + {d:e}: a₀ {got} against {want}, \
                         {:e} apart, the offsets' terms {terms:e}",
                        (got - want).abs()
                    );
                }
            }
        }
    }
}

/// **A window's derivative bounds and the whole turn's hold the exact
/// derivatives.** Over `(−½, ½)` about the stored point of an arc-held
/// ellipse, read along its seam (so its pair is `(a, 0)` and the window's
/// middle reads `κ = σ = 0`, `κ′ = 0`): each order's window bound at
/// least every sampled exact `|F⁽ⁿ⁾|` (red where the window's sups or
/// rates drop its half-width); over the turn, on its squared distance,
/// each order's whole-turn bound at least every sampled exact one (red
/// where `derivative_bound` reads `Σ Aₖ` for every order); the fourth's
/// window bound at least the exact `|F⁗|` sampled in it.
#[test]
fn derivative_bounds_hold_the_exact_derivatives() {
    let pos = held_at(1e4, (1.0, 0.0));
    let o = pos.at + Vec3::new(0.31, -0.22, 0.17);
    let window = (-0.5, 0.5);
    for f in [
        pos.height(pos.at, Vec3::unit_x()),
        pos.squared_distance(o, None),
    ] {
        let e = QPoly::values_of(&f);
        for n in 0..=4 {
            let over = f.derivative_over(n, window);
            let whole = f.derivative_bound(n);
            assert!(
                over <= whole,
                "degree {}: the window's F{n} bound {over:e} past the turn's {whole:e}",
                f.degree
            );
            for t in samples(window) {
                let ex = e.jet(t)[n].abs();
                assert!(
                    ex <= q(over),
                    "degree {}, θ {t}: |F{n}| ≤ {:e} past the window's {over:e}",
                    f.degree,
                    ex.magnitude_above()
                );
            }
            for t in turn(24) {
                let ex = e.jet(t)[n].abs();
                assert!(
                    ex <= q(whole),
                    "degree {}, θ {t}: |F{n}| ≤ {:e} past the turn's {whole:e}",
                    f.degree,
                    ex.magnitude_above()
                );
            }
        }
    }
}

/// **A degree-two polynomial less its first degree stays within the
/// bound `split_second` states, at every placement**: on each carrier's
/// squared distance from a point and from an axis, and on ellipses held
/// at each of the four phases and at the off-unit phase `(0.6, 0.8)`,
/// the exact polynomial less the first degree's values, at every sampled
/// angle, lies within the remainder's bound and the first degree's
/// coefficients' bounds; where the second harmonic is the ellipse's own
/// (not a circle's rounding) it reaches half the bound. Red where the
/// first degree's constant drops `(c₂₀ + c₀₂)/2` about a centre, or the
/// fold drops a term about an anchor.
#[test]
fn a_second_harmonics_remainder_stays_within_its_bound() {
    let mut polys = Vec::new();
    for (carrier, _) in carriers() {
        let k = carrier.conic().unwrap();
        let (o, axis) = beside(&k);
        let pos = k.position();
        let circle = matches!(carrier, Curve3::Circle(_));
        for w in [None, Some(axis)] {
            polys.push((format!("{carrier:?} {w:?}"), pos, o, w, !circle));
        }
    }
    for phase in PHASES.into_iter().chain([(0.6, 0.8)]) {
        let pos = held_at(1e3, phase);
        polys.push((
            format!("held at {phase:?}"),
            pos,
            pos.at + Vec3::new(2.0, -1.0, 0.5),
            None,
            true,
        ));
    }
    for (what, pos, o, w, reaches) in polys {
        let f = pos.squared_distance(o, w);
        let exact = stated_squared_distance(&pos, o, w);
        let (first, _, rest) = f.split_second();
        let e1 = QPoly::values_of(&first);
        let (ks, ss) = match first.held {
            Held::Centre => (1.0, 1.0),
            Held::Arc { phase } => (1.0 + phase.0.abs(), 1.0 + phase.1.abs()),
        };
        let carried = first.c[0][0].error + first.c[1][0].error * ks + first.c[0][1].error * ss;
        let mut worst = 0.0_f64;
        for t in turn(32) {
            let gap = exact.jet(t)[0].minus(&e1.jet(t)[0]);
            assert!(
                gap.cmp(&q(rest + carried)).is_le() && gap.cmp(&q(-(rest + carried))).is_ge(),
                "{what} θ {t}: the remainder {:e} past {rest:e} + {carried:e}",
                gap.bounds().1
            );
            worst = worst.max(gap.magnitude_above());
        }
        if reaches {
            assert!(
                worst > 0.5 * rest,
                "{what}: the remainder reaches {worst:e} of {rest:e}"
            );
        }
    }
}

/// The exact half-angle coefficients of `p` about the exact `anchor`.
fn half_angle_q(p: &QPoly, anchor: f64) -> Vec<Q> {
    let (s, c) = sin_cos_q(anchor);
    let two = q(2.0);
    let poly = |x: [Q; 3]| -> Vec<Q> {
        (0..9)
            .map(|n| if n < 3 { x[n].clone() } else { q0() })
            .collect()
    };
    let mul = |f: &[Q], g: &[Q]| -> Vec<Q> {
        (0..9)
            .map(|n| (0..=n).fold(q0(), |acc, k| acc.plus(&f[k].times(&g[n - k]))))
            .collect()
    };
    let kt = poly([
        c.minus(&p.phase.0),
        q0().minus(&two.times(&s)),
        q0().minus(&c.plus(&p.phase.0)),
    ]);
    let st = poly([
        s.minus(&p.phase.1),
        two.times(&c),
        q0().minus(&s.plus(&p.phase.1)),
    ]);
    let lift = poly([q(1.0), q0(), q(1.0)]);
    let pow = |b: &[Q], e: usize| (0..e).fold(poly([q(1.0), q0(), q0()]), |acc, _| mul(&acc, b));
    let d = usize::from(p.degree);
    let mut out = vec![q0(); 9];
    for (i, j) in monomials(p.degree) {
        let term = mul(&mul(&pow(&kt, i), &pow(&st, j)), &pow(&lift, d - i - j));
        for n in 0..9 {
            out[n] = out[n].plus(&p.c[i][j].times(&term[n]));
        }
    }
    out
}

/// **The half-angle coefficients' bounds hold the exact ones** (the
/// exact polynomial's, at the exact anchor): on [`far_difference`],
/// whose coefficients' formation dominates, and on an arc-held ellipse's
/// squared distance at each phase, about anchors beside the stored point
/// and across the turn. Red where the expansion drops the coefficients'
/// bounds, which the cone's deflated depth decides on.
#[test]
fn the_half_angle_bounds_hold_the_exact_coefficients() {
    let (f, exact) = far_difference();
    let mut cases = vec![("far difference".to_string(), f, exact)];
    for phase in PHASES {
        let pos = held_at(1e3, phase);
        let o = pos.at + Vec3::new(2.0, -1.0, 0.5);
        cases.push((
            format!("held at {phase:?}"),
            pos.squared_distance(o, None),
            stated_squared_distance(&pos, o, None),
        ));
    }
    for (what, f, e) in cases {
        for anchor in [1e-3, -0.4, 2.0, 3.1] {
            let (got, want) = (f.half_angle_rounded(anchor), half_angle_q(&e, anchor));
            for n in 0..=2 * usize::from(f.degree) {
                assert!(
                    within(got[n].value, &want[n], got[n].error),
                    "{what}, anchor {anchor}: a{n} {} is {:e} from the exact, bound {:e}",
                    got[n].value,
                    distance(got[n].value, &want[n]),
                    got[n].error
                );
            }
        }
    }
}

/// **The extremes about an anchor hold the exact ones**: heights of
/// arc-held ellipses at each phase, along a direction off every axis,
/// from a point beside the stored point. About an anchor of phase `k`
/// the exact extremes are `c₀ − k·(p, q) ± √(p² + q²)`; each end's bound
/// brackets them. Red where the anchor's extremes carry no bound.
#[test]
fn the_extremes_about_an_anchor_hold_the_exact_ones() {
    let mut moved = false;
    for a in [3.0, 1e3, 1e6] {
        for phase in PHASES {
            let frame = Frame::new(
                Point3::new(7.0e2, -3.0e2, 2.0e2),
                Vec3::new(0.3, -0.7, 0.9),
                Vec3::new(1.0, 0.4, -0.2),
            );
            let pos = Position::new(
                frame.origin(),
                (frame.u_ref(), frame.v_ref(), frame.axis()),
                (a, 0.3 * a),
                Held::Arc { phase },
            );
            let (o, n) = (
                pos.at + Vec3::new(0.31, -0.22, 0.17),
                Vec3::new(0.41, 0.53, -0.74),
            );
            let (h, e) = (pos.height(o, n), stated_height(&pos, o, n));
            let (lo, hi) = h.extremes_rounded();
            let p = e.c[1][0]
                .times(&e.c[1][0])
                .plus(&e.c[0][1].times(&e.c[0][1]));
            // The polynomial's own form's phase: `(1, 0)` about any anchor
            // a position states.
            let base = e.c[0][0]
                .minus(&e.c[1][0].times(&e.phase.0))
                .minus(&e.c[0][1].times(&e.phase.1));
            let ends = [
                (
                    hi,
                    q(hi.value).minus(&q(hi.error)).minus(&base),
                    q(hi.value).plus(&q(hi.error)).minus(&base),
                    q(hi.value).minus(&base),
                ),
                (
                    lo,
                    base.minus(&q(lo.value).plus(&q(lo.error))),
                    base.minus(&q(lo.value).minus(&q(lo.error))),
                    base.minus(&q(lo.value)),
                ),
            ];
            for (end, below, above, at) in ends {
                assert!(
                    brackets_root(&below, &above, &p),
                    "a {a:e}, phase {phase:?}: an extreme {end:?} misses the exact"
                );
                moved |= at.times(&at).minus(&p).cmp(&q(0.0)).is_ne();
            }
        }
    }
    assert!(moved, "some extreme is off the exact one");
}

/// **A height's bounded extent holds a trough in a window too small for
/// the window's own crest test**, which cancels to a few ulps of the
/// swing: on an arc-held ellipse of semi-axes `11388` and `5989` near
/// its anchor, the height along the inward normal at `t₀` from a point
/// `4.3e-9` outside has its trough at `t₀`, and over windows of `1.3·w`,
/// `w` from `2e-9` to `1e-7`, holding `t₀` off their middle, the
/// extent's lower end stays at or below the least of the height at 201
/// parameters and at `t₀`. The window's own test read an end for the
/// trough on 2096 of these 6000 windows, past it by up to `2e-15`.
#[test]
fn a_heights_bounded_extent_holds_a_trough_its_windows_test_cannot_see() {
    use crate::curves::boxes::ArcWindow;
    let s = Point3::new(243.867_409_790_033_66, -966.246_928_497_268_3, 0.125);
    let semi = (
        geom_core::Size::fixture(11_387.701_322_913_905),
        geom_core::Size::fixture(5_989.301_555_032_827),
    );
    let curve = Curve3::ellipse_anchored(s, Vec3::unit_z(), Vec3::unit_x(), semi).unwrap();
    let k = curve.conic().unwrap();
    let position = k.position();
    for i in 0..2000 {
        let t0 = -2.5e-6 + f64::from(i) * 1.0e-9;
        let d = k.derivative_at(t0);
        let normal = Vec3::new(d.y, -d.x, 0.0).normalize();
        let height = position.height(k.point_at(t0) + normal * 4.3e-9, -normal);
        for w in [2.0e-9, 1.0e-8, 1.0e-7] {
            let (lo, hi) = (t0 - 0.3 * w, t0 + w);
            let least = (0..=200)
                .map(|j| height.at(lo + (hi - lo) * f64::from(j) / 200.0))
                .fold(height.at(t0), f64::min);
            let (bound, _) = height.extent_rounded(&ArcWindow::new(lo, hi));
            assert!(
                bound.lower_end() <= least,
                "t₀ {t0:e}, w {w:e}: the extent's least {:e} past the height's {least:e}",
                bound.lower_end()
            );
        }
    }
}

/// **A height's extent over a window carries the window's own bound,
/// and it holds the exact height.** Heights of a far arc-held ellipse
/// (`a = 1e6`, each phase) and a centre-held one, along a direction off
/// every axis, over windows beside the stored point and across the turn:
/// the exact height at every sampled parameter (the exact polynomial at
/// the exact angle) lies within the extent's ends as bounded, and each
/// end's distance from the exact height there is within its bound (red
/// where the ends carry no bound, or the crest's chain or an end's own
/// reading is dropped). Beside an anchor at the seam's own vertex, whose
/// offsets cancel nothing, the bound is the window's, a thousandth of the
/// turn's or less (at the other phases an offset cancels to `u` there,
/// and the ends carry that).
#[test]
fn a_heights_extent_carries_its_windows_bound_and_holds_the_exact_height() {
    use crate::curves::boxes::ArcWindow;
    let frame = Frame::new(
        Point3::new(7.0e2, -3.0e2, 2.0e2),
        Vec3::new(0.3, -0.7, 0.9),
        Vec3::new(1.0, 0.4, -0.2),
    );
    let mut cases = Vec::new();
    for phase in PHASES {
        let pos = Position::new(
            frame.origin(),
            (frame.u_ref(), frame.v_ref(), frame.axis()),
            (1e6, 3e5),
            Held::Arc { phase },
        );
        cases.push((pos, Some(geom_core::Real::atan2(phase.1, phase.0))));
    }
    let centre = Position::new(
        frame.origin(),
        (frame.u_ref(), frame.v_ref(), frame.axis()),
        (1e3, 3e2),
        Held::Centre,
    );
    cases.push((centre, None));
    let mut reached = 0.0_f64;
    for (pos, anchor) in cases {
        let (o, n) = (
            pos.at + Vec3::new(0.31, -0.22, 0.17),
            Vec3::new(0.41, 0.53, -0.74),
        );
        let (h, e) = (pos.height(o, n), stated_height(&pos, o, n));
        let theta0 = anchor.unwrap_or(0.3);
        for (w0, w1) in [
            (theta0 - 1e-6, theta0 + 3e-6),
            (theta0 - 0.2, theta0 + 0.5),
            (-2.0, 2.0),
            (-3.0, 3.5),
        ] {
            let (lo, hi) = h.extent_rounded(&ArcWindow::new(w0, w1));
            for t in samples((w0, w1)) {
                let ex = e.jet(t).swap_remove(0);
                assert!(
                    q(lo.value)
                        .minus(&q(lo.error))
                        .minus(&ex)
                        .cmp(&q(0.0))
                        .is_le()
                        && q(hi.value)
                            .plus(&q(hi.error))
                            .minus(&ex)
                            .cmp(&q(0.0))
                            .is_ge(),
                    "{anchor:?} ({w0}, {w1}) θ {t}: the exact {:e} outside [{lo:?}, {hi:?}]",
                    ex.bounds().1
                );
            }
            for (end, t) in [(lo, w0), (lo, w1), (hi, w0), (hi, w1)] {
                if end.value == h.at(t) {
                    let ex = e.jet(t).swap_remove(0);
                    assert!(
                        within(end.value, &ex, end.error),
                        "{anchor:?} end at {t}: {end:?}"
                    );
                    reached = reached.max(distance(end.value, &ex) / end.error);
                }
            }
            if anchor == Some(0.0) && w1 - w0 < 1e-5 {
                let (turn, _) = h.extremes_rounded();
                assert!(
                    lo.error <= 1e-3 * turn.error,
                    "{anchor:?}: beside the anchor the bound {:e} is the window's, not the turn's {:e}",
                    lo.error,
                    turn.error
                );
            }
        }
    }
    assert!(
        reached > 1e-3,
        "an end's exact distance reaches its bound's scale ({reached:e})"
    );
}

/// **A round, axis-aligned conic's first-degree constant about an anchor
/// is the stored point's own, not re-based** (on a generic frame it also
/// carries `A`'s rounding, `u·a²`, within its bound). A round ellipse held at its seam vertex on an
/// axis-aligned frame (so `c₂₀ − c₀₂` and `c₁₁` are exactly zero), `a`
/// from `1e4` to `1e9`, its squared distance from a point `0.42 m`
/// beside the anchor: the first degree read at the anchor is the
/// constant `c₀₀` to its own rounding, and holds the exact squared
/// distance within its bound. Red where the constant is summed through
/// `(c₂₀ + c₀₂)/2 ~ a²` and back (`−128 m²` at `1e9` against `0.17`).
#[test]
fn a_round_axis_aligned_conics_first_degree_constant_is_the_stored_points_own() {
    for a in [1e4, 1e6, 1e8, 1e9] {
        let pos = Position::new(
            Point3::new(0.5, -0.25, 0.125),
            (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()),
            (a, a),
            Held::Arc { phase: (1.0, 0.0) },
        );
        let o = pos.at + Vec3::new(-0.3, 0.24, 0.18);
        let f = pos.squared_distance(o, None);
        let (first, _, _) = f.split_second();
        let (got, own) = (first.c[0][0], f.c[0][0]);
        assert!(
            (got.value - own.value).abs() <= 4.0 * geom_core::UNIT_ROUNDOFF * own.value.abs(),
            "a {a:e}: the first degree's constant {} against the stored point's {}",
            got.value,
            own.value
        );
        let exact = stated_squared_distance(&pos, o, None);
        assert!(
            within(got.value, &exact.c[0][0], got.error),
            "a {a:e}: {got:?} misses the exact {:e}",
            exact.c[0][0].bounds().1
        );
    }
}

/// A polynomial with each coefficient's value and bound as given.
fn stated_with_bounds(held: Held<f64>, terms: &[((usize, usize), f64, f64)]) -> ConicPoly<f64> {
    let mut p = ConicPoly::zero(held);
    for &((i, j), v, e) in terms {
        p.c[i][j] = geom_core::Rounded::exact(v).with_charge(e);
        p.mag[i][j] = v.abs() + e;
        p.degree = p.degree.max(u8::try_from(i + j).unwrap());
    }
    p
}

/// **Each charge covers what its coefficients' bounds admit**, on poses
/// where that charge alone stands between the reading and the exact
/// polynomial the bounds admit (review 9150 r1's separating poses):
/// - about a centre, `c₁₁ = 0 ± δ` alone: the remainder `δ·κσ` reaches
///   `δ/2`, so `split_second`'s bound is at least that (red where it
///   drops its coefficients' bounds);
/// - about an anchor at `(1, 0)`, `c₂₀ = 1 ± e` alone: `|F″(π)|` is `4`
///   and `F(π)` moves by `4e`, so the window's `F″` bound about `π` and
///   the noise cover both (red where the turn's sups are read as `1`);
/// - about that anchor, the first degree `p = 1 ± 10⁻³`: the trough
///   `−2p` reaches `−2.002` (red where the extremes drop the pair's
///   bound);
/// - about a centre, `p = 1 ± 10⁻³`, a window holding the crest: the
///   window's crest reaches `1.001` (red where the crest inside a window
///   drops the coefficients' bounds);
/// - about each phase, exact coefficients and a generic pair: the
///   extremes' own chain is all their bound, and it holds the exact
///   extremes (red where the chain's operations go uncharged).
#[test]
fn each_charge_covers_what_its_coefficients_bounds_admit() {
    let delta = 1e-6;
    let p = stated_with_bounds(Held::Centre, &[((1, 1), 0.0, delta)]);
    let (_, _, rest) = p.split_second();
    assert!(
        rest >= 0.5 * delta,
        "the remainder δκσ reaches δ/2: rest {rest:e}"
    );

    let anchor = Held::Arc { phase: (1.0, 0.0) };
    let e = 1e-6;
    let p = stated_with_bounds(anchor, &[((2, 0), 1.0, e)]);
    let pi = core::f64::consts::PI;
    let exact = QPoly::values_of(&p).jet(pi)[2].abs();
    let over = p.derivative_over(2, (pi - 0.01, pi + 0.01));
    assert!(
        q(over) >= exact,
        "|F″(π)| ≤ {:e} past the window's {over}",
        exact.magnitude_above()
    );
    assert!(
        p.noise() >= 4.0 * e,
        "F(π) moves by 4e under c₂₀'s bound: noise {:e}",
        p.noise()
    );

    let p = stated_with_bounds(anchor, &[((1, 0), 1.0, 1e-3)]);
    let (lo, _) = p.extremes_rounded();
    assert!(
        q(lo.value).minus(&q(lo.error)).cmp(&q(-2.002)).is_le(),
        "the trough −2p reaches −2.002 under p's bound: {lo:?}"
    );

    let p = stated_with_bounds(Held::Centre, &[((1, 0), 1.0, 1e-3)]);
    let (_, hi) = p.extent_rounded(&crate::curves::boxes::ArcWindow::new(-0.5, 0.5));
    assert!(
        q(hi.value).plus(&q(hi.error)).cmp(&q(1.001)).is_ge(),
        "a crest inside the window reaches 1.001 under p's bound: {hi:?}"
    );

    let mut moved = false;
    for phase in PHASES {
        // A fixed walk of generic pairs (a fixture, not a search): enough
        // that the crest's chain rounds past one rounding of its result.
        let mut x = 0x9e37_79b9_u64;
        let mut next = move || {
            x = x
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (x >> 11) as f64 / (1_u64 << 53) as f64 - 0.5
        };
        let pairs: Vec<(f64, f64)> = (0..200).map(|_| (next(), next())).collect();
        for (pv, qv) in pairs {
            let f = stated_exactly(Held::Arc { phase }, &[((1, 0), pv), ((0, 1), qv)]);
            let e = QPoly::values_of(&f);
            let (lo, hi) = f.extremes_rounded();
            let p2 = e.c[1][0]
                .times(&e.c[1][0])
                .plus(&e.c[0][1].times(&e.c[0][1]));
            let base = q0()
                .minus(&e.c[1][0].times(&q(phase.0)))
                .minus(&e.c[0][1].times(&q(phase.1)));
            let ends = [
                (
                    hi,
                    q(hi.value).minus(&q(hi.error)).minus(&base),
                    q(hi.value).plus(&q(hi.error)).minus(&base),
                    q(hi.value).minus(&base),
                ),
                (
                    lo,
                    base.minus(&q(lo.value).plus(&q(lo.error))),
                    base.minus(&q(lo.value).minus(&q(lo.error))),
                    base.minus(&q(lo.value)),
                ),
            ];
            for (end, below, above, at) in ends {
                assert!(
                    brackets_root(&below, &above, &p2),
                    "{phase:?} ({pv}, {qv}): {end:?} misses the exact"
                );
                moved |= at.times(&at).minus(&p2).cmp(&q(0.0)).is_ne();
            }
        }
    }
    assert!(moved, "some exact extreme is off its computed value");
}

/// **Two polynomials about anchors of different phases do not
/// combine**: their coefficients are of different functions of `θ`.
#[test]
#[should_panic(expected = "different placements")]
fn polynomials_about_two_phases_do_not_combine() {
    let one = stated_exactly(Held::Arc { phase: (1.0, 0.0) }, &[((1, 0), 1.0)]);
    let other = stated_exactly(Held::Arc { phase: (0.0, 1.0) }, &[((1, 0), 1.0)]);
    let _ = one.sum(&other);
}

/// **A trough beside an arc-held ellipse's anchor reads at its own size**
/// ([`ConicPoly::extent_rounded`]): the ellipse of semi-axes `(a, 0.6a)`
/// held at its vertex `S`, and the height from `c = S + δ·u` (`δ` formed
/// by Sterbenz) along `−u`, whose trough is `δ` at the vertex, the arc
/// curving away from `c`. Over a metre of arc about the vertex, on a
/// symmetric window and on windows holding it off their middle, the
/// extent's least lies at or below `δ` and short of it by no more than
/// `1.5e-15` m, at every size to the edge certificate's limit; at
/// `Interval` (`a = 1e4`) its enclosure's lower end likewise. A crest read
/// through the whole swing's chain charges `u·a` here instead.
#[test]
fn a_trough_beside_an_anchor_reads_at_its_own_size() {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real};
    let s = Point3::new(0.25, -0.5, 0.125);
    let (z, x) = (Vec3::unit_z(), Vec3::unit_x());
    for a in [1.0e2, 1.0e4, 1.0e6, 1.7e6] {
        let semi = (
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(0.6 * a),
        );
        let curve = Curve3::ellipse_anchored(s, z, x, semi).unwrap();
        let k = curve.conic().unwrap();
        let c = Point3::new(s.x + 1.0e-3, s.y, s.z);
        let delta = c.x - s.x;
        let height = k.height_along(c, -x);
        let w = 1.0 / (0.6 * a);
        for (f0, f1) in [(-1.0, 1.0), (-0.3, 1.0), (-0.011, 1.0), (-1.0, 0.37)] {
            let window = crate::curves::boxes::ArcWindow::new(f0 * w, f1 * w);
            let (lo, _) = height.extent_rounded(&window);
            let least = lo.lower_end();
            let what = format!("a = {a:e} over ({f0}, {f1})");
            assert!(
                least <= delta,
                "{what}: {least:e} past the trough {delta:e}"
            );
            assert!(
                delta - least <= 1.5e-15,
                "{what}: {least:e} short of {delta:e}"
            );
        }
    }
    let i = Interval::from_f64;
    let a = 1.0e4;
    let semi = (
        geom_core::Size::fixture(i(a)),
        geom_core::Size::fixture(i(0.6 * a)),
    );
    let si = Point3::new(i(s.x), i(s.y), i(s.z));
    let curve = Curve3::ellipse_anchored(si, Vec3::unit_z(), Vec3::unit_x(), semi).unwrap();
    let k = curve.conic().unwrap();
    let cx = s.x + 1.0e-3;
    let delta = cx - s.x;
    let height = k.height_along(Point3::new(i(cx), i(s.y), i(s.z)), -Vec3::unit_x());
    let w = 1.0 / (0.6 * a);
    for (f0, f1) in [(-1.0, 1.0), (-0.3, 1.0)] {
        let window = crate::curves::boxes::ArcWindow::new(i(f0 * w), i(f1 * w));
        let (lo, _) = height.extent_rounded(&window);
        let least = lo.lower_end().lo();
        let what = format!("Interval, a = 1e4 over ({f0}, {f1})");
        assert!(
            least <= delta,
            "{what}: {least:e} past the trough {delta:e}"
        );
        assert!(
            delta - least <= 1.5e-15,
            "{what}: {least:e} short of {delta:e}"
        );
    }
}

/// **A height along a direction near the conic's axis holds the exact
/// height's jet, its pair's bound the measured distance from the stated
/// pair.** Arc-held ellipses (`a = 1` to `1e6`, `b/a = 0.37, 1e-3`) on
/// generic frames, along `0.3·û + â`: at the anchor and beside it, each
/// jet entry is within its bound of the exact one (the stored numbers,
/// the exact angle). There the pair's bound is nearly all its measured
/// distance from the stated pair, so the entry can stand close to its
/// bound; the row states the worst ratio it reads.
#[test]
fn a_height_near_the_axis_holds_its_exact_jet() {
    let mut worst = 0.0_f64;
    for (k, (axis, seam)) in [
        (Vec3::new(2.0, 2.0, 1.0), Vec3::new(1.0, -2.0, 2.0)),
        (Vec3::new(1e-3, -0.4, 1.0), Vec3::new(1.0, -2.0, 2.0)),
        (Vec3::new(0.3, -0.7, 0.9), Vec3::new(1.0, 0.4, -0.2)),
    ]
    .into_iter()
    .enumerate()
    {
        let frame = Frame::new(
            Point3::new(3.5e3, -1e3, 2e3 + f64::from(k as u8)),
            axis,
            seam,
        );
        for a in [1.0, 1e2, 1e4, 1e6] {
            for ratio in [0.37, 1e-3] {
                let pos = Position::new(
                    frame.origin(),
                    (frame.u_ref(), frame.v_ref(), frame.axis()),
                    (a, ratio * a),
                    Held::Arc { phase: (1.0, 0.0) },
                );
                let n = frame.u_ref() * 0.3 + frame.axis();
                let o = pos.at + Vec3::new(1.0, 2.0, -1.0);
                let (h, e) = (pos.height(o, n), stated_height(&pos, o, n));
                for t in [0.0, 2e-7, -1e-3, 0.3] {
                    let (jet, ex) = (h.jet_at(t), e.jet(t));
                    for i in 0..4 {
                        let d = distance(jet[i].value, &ex[i]);
                        assert!(
                            within(jet[i].value, &ex[i], jet[i].error),
                            "a {a:e} b/a {ratio} frame {k} θ {t}: F{i} {d:e} past its bound {:e}",
                            jet[i].error
                        );
                        if jet[i].error > 0.0 {
                            worst = worst.max(d / jet[i].error);
                        }
                    }
                }
            }
        }
    }
    println!("the worst jet entry stands at {worst} of its bound");
    assert!(worst > 0.0, "some entry is off the exact one");
}

/// **A constant's own bound is kept**: adding it carries the bound whole,
/// and multiplying by it carries the bound times the value, whatever the
/// polynomial's own coefficients are charged.
#[test]
fn a_constants_bound_is_carried_into_a_sum_and_a_product() {
    use geom_core::Rounded;
    use geom_core::canonical_form::{Constants as _, FormTerm};
    let charge = 1e-3;
    let k = Rounded::exact(0.75).with_charge(charge);
    for (carrier, span) in carriers() {
        let conic = carrier.conic().unwrap();
        let (o, _) = beside(&conic);
        let f = conic.position().squared_distance(o, None);
        for t in samples(span) {
            let (own, sum, product) = (
                f.value_at(t),
                f.raised(k).value_at(t),
                FormTerm::scaled(&f, k).value_at(t),
            );
            assert!(sum.error >= charge, "{carrier:?} θ {t:e}: {}", sum.error);
            let least = charge * own.value.abs() * (1.0 - 1e-9);
            assert!(
                product.error >= least,
                "{carrier:?} θ {t:e}: {} under {least}",
                product.error
            );
        }
    }
}
