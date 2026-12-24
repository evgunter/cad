//! Review probe for PR 10303: a loop's views against its base opening at an
//! enclosure scalar and at f64, and the run-back of each carrier kind.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, missing_docs)]
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, PeriodicNurbs3};
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, Real, Vec3};

fn loops() -> Vec<PeriodicNurbs3<f64>> {
    let mut out = Vec::new();
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    for n in [5usize, 8, 13, 21] {
        for _ in 0..6 {
            let pts: Vec<_> = (0..n)
                .map(|i| {
                    let a = (i as f64 + 0.6 * rnd()) / n as f64 * core::f64::consts::TAU;
                    let r = 1.0 + 0.3 * rnd();
                    Point3::new(r * a.cos() + 0.37, r * a.sin() - 1.1, 0.2 * (2.0 * a).sin() + 0.1 * rnd())
                })
                .collect();
            out.push(PeriodicNurbs3::interpolate(&pts).unwrap());
        }
    }
    out
}

fn overlap(a: Interval, b: Interval) -> bool {
    a.lo() <= b.hi() && b.lo() <= a.hi()
}

fn gap(a: Interval, b: Interval) -> f64 {
    (a.lo() - b.hi()).max(b.lo() - a.hi()).max(0.0)
}

/// Whether the base opening and a view cut inside the base turn enclose one curve.
#[test]
fn a_view_inside_the_base_turn_against_the_base_opening_over_a_box() {
    let (mut disjoint, mut total, mut worst, mut worst_f64) = (0usize, 0usize, 0.0_f64, 0.0_f64);
    let (mut disjoint_past, mut total_past, mut worst_past, mut worst_past_f64) = (0usize, 0usize, 0.0_f64, 0.0_f64);
    for lp in loops() {
        let (b0, b1) = lp.base_span();
        let turn = b1 - b0;
        let boxed = Curve3::Periodic(Arc::new(lp.clone())).fixture_at::<Interval>(geom_core::lift::Embed);
        let Curve3::Periodic(bx) = &boxed else { unreachable!() };
        let base_i = bx.base_opening();
        let base_f = lp.base_opening();
        for (s0, s1) in [(0.05, 0.95), (0.3, 0.999), (0.6, 1.0), (0.0, 0.4), (0.9, 0.99)] {
            let (a, b) = (b0 + s0 * turn, b0 + s1 * turn);
            let (Ok(view_i), Ok(view_f)) = (bx.clamped_view((a, b)), lp.clamped_view((a, b))) else { continue };
            for k in 0..=64 {
                let t = a + (b - a) * f64::from(k) / 64.0;
                let (p, q) = (base_i.eval(Interval::from_f64(t)), view_i.eval(Interval::from_f64(t)));
                total += 1;
                let g = gap(p.x, q.x).max(gap(p.y, q.y)).max(gap(p.z, q.z));
                if !(overlap(p.x, q.x) && overlap(p.y, q.y) && overlap(p.z, q.z)) {
                    disjoint += 1;
                    worst = worst.max(g);
                }
                worst_f64 = worst_f64.max((base_f.eval(t) - view_f.eval(t)).norm());
            }
        }
        // a view past the base turn, against the base opening a turn back
        for (s0, s1) in [(0.5, 1.25), (0.9, 1.6), (1.0, 1.9)] {
            let (a, b) = (b0 + s0 * turn, b0 + s1 * turn);
            let (Ok(view_i), Ok(view_f)) = (bx.clamped_view((a, b)), lp.clamped_view((a, b))) else { continue };
            for k in 0..=64 {
                let t = a + (b - a) * f64::from(k) / 64.0;
                if t <= b1 { continue; }
                let back = t - lp.period();
                if back < b0 || back > b1 { continue; }
                let (p, q) = (base_i.eval(Interval::from_f64(back)), view_i.eval(Interval::from_f64(t)));
                total_past += 1;
                let g = gap(p.x, q.x).max(gap(p.y, q.y)).max(gap(p.z, q.z));
                if g > 0.0 { disjoint_past += 1; worst_past = worst_past.max(g); }
                worst_past_f64 = worst_past_f64.max((base_f.eval(back) - view_f.eval(t)).norm());
            }
        }
    }
    println!("VIEWS inside base turn: {disjoint}/{total} box evaluations disjoint from the base opening's, worst gap {worst:e}; f64 worst |base - view| {worst_f64:e}");
    println!("VIEWS past the turn (t - T rounded): {disjoint_past}/{total_past} disjoint, worst gap {worst_past:e}; f64 worst {worst_past_f64:e}");
}

fn net(knots: Vec<f64>, pts: Vec<Point3<f64>>) -> Curve3<f64> {
    let kv = KnotVector::clamped(knots, 3).unwrap();
    let w = vec![1.0; pts.len()];
    Curve3::Nurbs(Arc::new(NurbsCurve3::new(kv, pts, w).unwrap()))
}

/// Run back twice against the curve itself, by content, and the point at −t.
#[test]
fn run_back_of_each_kind() {
    let frame = || geom::Frame::new(Point3::new(0.1, -0.2, 0.3), Vec3::unit_z(), Vec3::unit_x());
    let size = geom_core::Size::fixture;
    let p = |x: f64, y: f64, z: f64| Point3::new(x, y, z);
    let pts = vec![p(0.0, 0.0, 0.0), p(1.0, 0.5, -0.0), p(2.0, -0.5, 0.25), p(3.0, 0.0, 0.0), p(4.0, 1.0, 1.0)];
    let kinds: Vec<(&str, Curve3<f64>, (f64, f64))> = vec![
        ("net [0,1]", net(vec![0.0, 0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0, 1.0], pts.clone()), (0.1, 0.9)),
        ("net [-0,1] (a negative zero first knot)", net(vec![-0.0, -0.0, -0.0, -0.0, 0.4, 1.0, 1.0, 1.0, 1.0], pts.clone()), (0.1, 0.9)),
        ("net [-1,1] with a 0 knot", net(vec![-1.0, -1.0, -1.0, -1.0, 0.0, 1.0, 1.0, 1.0, 1.0], pts.clone()), (-0.7, 0.9)),
        ("net [-1,1] with a -0 knot", net(vec![-1.0, -1.0, -1.0, -1.0, -0.0, 1.0, 1.0, 1.0, 1.0], pts.clone()), (-0.7, 0.9)),
        ("loop", Curve3::Periodic(Arc::new(loops().remove(3))), (0.2, 0.9)),
        ("line", Curve3::line(p(0.0, 1.0, 0.5), geom::stated_direction(Vec3::unit_x())), (-1.0, 2.0)),
        ("circle", Curve3::circle(Point3::origin(), Vec3::unit_z(), size(1.5), Vec3::unit_x()), (0.3, 5.0)),
        ("ellipse", Curve3::Ellipse(geom::Ellipse::new(frame(), size(2.0), size(1.0))), (0.3, 5.0)),
        ("spiric", Curve3::Spiric { frame: frame(), ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()), offset: 0.75 }, (0.3, 2.0)),
        ("spiric offset 0", Curve3::Spiric { frame: frame(), ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()), offset: 0.0 }, (0.3, 2.0)),
        ("spiric offset -0", Curve3::Spiric { frame: frame(), ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()), offset: -0.0 }, (0.3, 2.0)),
    ];
    for (name, c, (a, b)) in kinds {
        let back = geom_brep::carrier_run_back(&c);
        let twice = geom_brep::carrier_run_back(&back);
        let bits = c.same_content_by(&twice, |x: f64, y: f64| x.same_value(y));
        let eq = c.same_content(&twice);
        let self_rev = c.same_content_by(&back, |x: f64, y: f64| x.same_value(y));
        let mut worst = 0.0_f64;
        let mut worst_box = 0.0_f64;
        let (ci, bi) = (c.fixture_at::<Interval>(geom_core::lift::Embed), geom_brep::carrier_run_back(&c.fixture_at::<Interval>(geom_core::lift::Embed)));
        for k in 0..=200 {
            let t = a + (b - a) * f64::from(k) / 200.0;
            worst = worst.max((c.eval(t) - back.eval(-t)).norm());
            let (p, q) = (ci.eval(Interval::from_f64(t)), bi.eval(Interval::from_f64(-t)));
            worst_box = worst_box.max(gap(p.x, q.x).max(gap(p.y, q.y)).max(gap(p.z, q.z)));
        }
        println!("RUNBACK {name}: twice-is-itself by bits {bits}, by == {eq}; equals its own reversal {self_rev}; f64 worst |c(t) - back(-t)| {worst:e}; box worst gap {worst_box:e}");
    }
}
