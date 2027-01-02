//! Review probes of PR 12470: `planar_moment` against exact figures.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
use geom::Curve3;
use geom_brep::props::{LoopEdge, planar_moment};
use geom_core::test_support::RawEnds;
use geom_core::{Interval, Point3, Size, Vec3};

fn z() -> Vec3<f64> {
    Vec3::new(0., 0., 1.)
}
fn p(x: f64, y: f64) -> Point3<f64> {
    Point3::new(x, y, 0.)
}
fn seg(a: Point3<f64>, b: Point3<f64>, i: u32) -> LoopEdge<f64> {
    let (l, n) = geom::Line::chord(a, b);
    LoopEdge::hand_built(Curve3::line(l.origin, l.dir), 0., n, true, i, i + 1)
}
fn centroid(e: &[LoopEdge<f64>], at: Point3<f64>) -> (f64, Vec3<f64>) {
    let (a, m) = planar_moment(e, at, z());
    (a / 2., m / (a / 2.))
}

#[test]
fn m1_exact_figures() {
    use core::f64::consts::{PI, TAU};
    // A sliver, 1 m by w, far off.
    for (o, w) in [(0., 1e-6), (1000., 1e-6), (1000., 1e-9), (1e6, 1e-6)] {
        let c = [p(o, o), p(o + 1., o), p(o + 1., o + w), p(o, o + w)];
        let e: Vec<_> = (0..4).map(|i| seg(c[i], c[(i + 1) % 4], i as u32)).collect();
        let (a, g) = centroid(&e, c[0]);
        println!("sliver w {w:e} at {o}: area {a:e}, centroid off {:e} {:e}", g.x - 0.5, g.y - w / 2.);
    }
    // A segment of a circle of radius r over the chord 2h: exact figures.
    for (r, span) in [(1., TAU - 1e-3), (1., TAU - 1e-9), (1., PI), (1., 1e-2), (1e3, 1e-5), (1e6, 1e-8), (1e9, 1e-11)] {
        // the middle point at the origin, the centre at (-r, 0)
        let circle = Curve3::circle(p(-r, 0.), z(), Size::fixture(r), Vec3::new(1., 0., 0.));
        let (t0, t1) = (-span / 2., span / 2.);
        let arc = LoopEdge::hand_built(circle.clone(), t0, t1, true, 0, 1);
        let (a, b) = (circle.eval(t0), circle.eval(t1));
        let (area, g) = centroid(&[arc, seg(b, a, 1)], a);
        let g = a + g;
        // centroid from the middle point: x = -r + (4 r sin^3(s/2)) / (3 (s - sin s)); by series when small
        let want = if span < 0.1 { -(r * span * span / 8.) * (3. / 5.) } else { -r + 4. * r * (span / 2.).sin().powi(3) / (3. * (span - span.sin())) };
        let sag = r * (1. - (span / 2.).cos());
        println!("segment r {r:e} span {span:e}: area {area:e}, x {:e} want {want:e} (sagitta {sag:e}), y {:e}", g.x, g.y);
    }
    // Half an ellipse 3 by 1: centroid 4b/(3 pi) up.
    let e = Curve3::ellipse(p(5., 5.), z(), Size::fixture(3.), Size::fixture(1.), Vec3::new(1., 0., 0.)).unwrap();
    let (a, b) = (e.eval(0.), e.eval(PI));
    let (area, g) = centroid(&[LoopEdge::hand_built(e, 0., PI, true, 0, 1), seg(b, a, 1)], a);
    let g = a + g;
    println!("half ellipse: area err {:e}, off {:e} {:e}", area - 1.5 * PI, g.x - 5., g.y - 5. - 4. / (3. * PI));
}

/// A closed spline of many lobes as one periodic edge, and a rational arc of
/// uneven weights.
#[test]
fn m2_sums() {
    for (teeth, deep) in [(4_usize, 0.2), (12, 0.2), (40, 0.2), (200, 0.2), (200, 0.02)] {
        let n = teeth * 4;
        // Lobes whose depth grows round it, so that its centroid is off the middle.
        let net: Vec<_> = (0..n)
            .map(|i| {
                let t = core::f64::consts::TAU * i as f64 / n as f64;
                let r = 1. + deep * (if i % 4 < 2 { 1. } else { -1. }) * (1.5 + t.cos());
                p(r * t.cos(), r * t.sin())
            })
            .collect();
        let knots: Vec<f64> = (0..n).map(|i| i as f64).collect();
        let c = geom::PeriodicNurbs3::new(3, knots, net, n as f64).unwrap();
        let c = Curve3::Periodic(std::sync::Arc::new(c));
        let at = c.eval(0.);
        let (a, m) = planar_moment(&[LoopEdge::hand_built(c.clone(), 0., n as f64, true, 0, 0)], at, z());
        let k = 400 * n;
        let (mut wa, mut wm) = (0., Vec3::new(0., 0., 0.));
        for i in 0..k {
            let s = |i: usize| c.eval(n as f64 * i as f64 / k as f64) - at;
            let (x, y) = (s(i), s((i + 1) % k));
            let t = x.cross(y).dot(z());
            wa += t;
            wm = wm + (x + y) * (t / 6.);
        }
        let (g, w) = (m / (a / 2.), wm / (wa / 2.));
        println!("periodic, {teeth} lobes {deep}: area {:.6} true {:.6}; centroid off by {:e} of a width of 2", a / 2., wa / 2., (g - w).norm());
    }
    for w in [1., 10., 100., 1000., 1e-2, 1e-3] {
        let kv = geom_core::spline::KnotVector::clamped(vec![0., 0., 0., 1., 1., 1.], 2).unwrap();
        let knots = geom_core::spline::Knots::from(kv).fixture_at(|x| x);
        let c = Curve3::Nurbs(std::sync::Arc::new(geom::NurbsCurve3::new(knots, vec![p(1., 0.), p(1., 1.), p(0., 1.)], vec![1., w, 1.]).unwrap()));
        let at = c.eval(0.);
        let (a, m) = planar_moment(&[LoopEdge::hand_built(c.clone(), 0., 1., true, 0, 1), seg(p(0., 1.), p(1., 0.), 1)], at, z());
        let k = 2_000_000;
        let (mut wa, mut wm) = (0., Vec3::new(0., 0., 0.));
        let s = |i: usize| { let u = i as f64 / k as f64; let u = u * u * (3. - 2. * u); c.eval(u) - at };
        for i in 0..k {
            let (x, y) = (s(i), s(i + 1));
            let t = x.cross(y).dot(z());
            wa += t;
            wm = wm + (x + y) * (t / 6.);
        }
        println!("rational w {w}: area {:.6} true {:.6}; centroid {:.3?} off by {:e}", a / 2., wa / 2., { let g = at + m / (a / 2.); (g.x + g.y, g.x) }, (m / (a / 2.) - wm / (wa / 2.)).norm());
    }
}

/// An arc whose span is boxed: how wide, and that it holds its members.
#[test]
fn m3_boxed_arcs() {
    for (r, half) in [(1e-2, 1e-4), (1., 1e-4), (1e3, 1e-6)] {
        let i = |x: f64| Interval::from_bounds(x, x);
        let b = |x: f64, w: f64| Interval::from_bounds(x - w, x + w);
        let zi = Vec3::new(i(0.), i(0.), i(1.));
        let circle = Curve3::circle(Point3::new(i(-r), i(0.), i(0.)), zi, Size::fixture(i(r)), Vec3::new(i(1.), i(0.), i(0.)));
        let s = 0.01 / r; // a chord of about 1 cm
        let arc = LoopEdge::hand_built(circle.clone(), b(-s / 2., half * s), b(s / 2., half * s), true, 0, 1);
        let (p0, p1) = (circle.eval(b(-s / 2., half * s)), circle.eval(b(s / 2., half * s)));
        let far = Point3::new(i(-0.01), i(0.), i(0.));
        let line = |x: Point3<Interval>, y: Point3<Interval>, k| { let (l, n) = geom::Line::chord(x, y); LoopEdge::hand_built(Curve3::line(l.origin, l.dir), i(0.), n, true, k, k + 1) };
        let (a, m) = planar_moment(&[arc, line(p1, far, 1), line(far, p0, 2)], p0, zi);
        let g = m / (a * i(0.5));
        println!("boxed arc r {r}: area [{:e}, {:e}], centroid x width {:e}, y width {:e}", a.lo(), a.hi(), g.x.hi() - g.x.lo(), g.y.hi() - g.y.lo());
    }
}
