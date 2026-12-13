//! The polynomial along a conic read against the conic's own points:
//! its value and jet against the reading formed from the point at `θ`,
//! its bound against that reading's distance, its half-angle
//! coefficients against its value, its range against its samples, on a
//! circle, a centre-held ellipse and a far ellipse held on its arc.

use geom_core::{Point3, UnitVec3, Vec3};

use super::{Conic, ConicPoly, Ellipse, Frame};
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
/// the window holds the fourth derivative read as a difference.** Red if
/// the Taylor spread is short, or the window's sups read past its turn.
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
        assert!(f.fourth_over(span) <= f.fourth_bound(), "{carrier:?}");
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
/// frame.** A circle of radius `1e6` on a frame whose seam leans `28u`
/// toward its axis, admitted as stated (`Frame::admitted`): the square
/// frame's pair differs from the stated curve's by `a·(u·â)(â·n)`, about
/// `6e-9` m along the axis. At each sampled angle the height's value lies
/// within its bound of the stated point's height, enclosed at `Interval`
/// with the scalar's own `(cos θ, sin θ)` read as exact. Red where the
/// skew goes uncharged (1.5× the bound at this lean).
#[test]
fn a_heights_bound_holds_on_an_admitted_skewed_frame() {
    use geom_core::{Bounds, Interval, Real};
    let u = f64::EPSILON / 2.0;
    for lean in [20.0, 28.0] {
        let seam = Vec3::new(1.0, 0.0, lean * u);
        let frame = Frame::admitted(Point3::new(3.0, -2.0, 1.0), Vec3::unit_z(), seam)
            .unwrap_or_else(|| panic!("a lean of {lean}u is admitted"));
        let radius = 1e6;
        let circle = super::Circle::new(frame, geom_core::Size::fixture(radius));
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
/// on its square. Red where the expansion's rounding is charged again
/// beside the noise, which already holds it.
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
        }
    }
}

/// **A degree-two polynomial's remainder past its first degree stays
/// within the bound `split_second` states**, about an anchor too: on the
/// arc-held ellipse (phase `(1, 0)`, so `|κ| ≤ 2` and `|σ| ≤ 1`), the
/// squared distance less its first degree at every sampled angle, the
/// half turn from the anchor among them, where `κ² − σ² = 4`. Red where
/// `|κ² − σ²|` is bounded by `(ks² + ss²)/2` (`1.25` there).
#[test]
fn a_second_harmonics_remainder_stays_within_its_bound_about_an_anchor() {
    let [.., (carrier, _)] = carriers();
    let k = carrier.conic().unwrap();
    let (o, _) = beside(&k);
    let f = k.position().squared_distance(o, None);
    let (first, _, rest) = f.split_second();
    let mut worst = 0.0_f64;
    for i in 0..=64 {
        let t = -core::f64::consts::PI + f64::from(i) * core::f64::consts::TAU / 64.0;
        let (v, w) = (f.value_at(t), first.value_at(t));
        worst = worst.max((v.value - w.value).abs() - v.error - w.error);
    }
    assert!(
        worst <= rest,
        "the remainder reaches {worst:e} past the stated {rest:e}"
    );
    assert!(
        worst > 0.5 * rest,
        "the row reaches the bound's scale: {worst:e} of {rest:e}"
    );
}

/// **A height's extent over a window holds the stated points' heights
/// within its bound**: on each carrier, along a tilted direction, every
/// sampled point's height, read at `Interval` from the stated numbers,
/// lies inside the bounded extent, and each end's bound is at least one
/// rounding of the end itself. Red where the ends carry no bound.
#[test]
fn a_heights_extent_holds_its_window_within_its_bound() {
    use geom_core::{Bounds, Interval, Real};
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
        let ci = carrier.map_scalar(geom_core::lift::Stated(Interval::from_f64));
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
