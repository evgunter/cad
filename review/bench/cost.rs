use geom::Curve3;
use geom_brep::curve_pair::{Span, meet};
use geom_core::{Band, Interval, Point3, Real, Size, Vec3};
use std::time::Instant;
fn conic<T: Real>(c: [f64; 2], u: [f64; 2], (a, b): (f64, f64), f: impl Fn(f64) -> T + Copy) -> Curve3<T> {
    let p = Point3::new(f(c[0]), f(c[1]), f(0.0));
    let z = Vec3::new(f(0.0), f(0.0), f(1.0));
    let x = Vec3::new(f(u[0]), f(u[1]), f(0.0));
    let s = |v: f64| Size::fixture(v).lifted(&geom_core::lift::Stated(f));
    if a == b { Curve3::circle(p, z, s(a), x) } else { Curve3::Ellipse(geom::Ellipse::new(geom::Frame::new(p, z, x), s(a), s(b))) }
}
fn main() {
    let eps = 1e-9;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let pairs = [
        ("two circles, outside", conic([0.0, 0.0], [1.0, 0.0], (1.0, 1.0), |x| x), conic([1.4, 0.0], [1.0, 0.0], (0.4, 0.4), |x| x)),
        ("two circles, inside", conic([0.0, 0.0], [1.0, 0.0], (1.0, 1.0), |x| x), conic([0.75, 0.0], [1.0, 0.0], (0.25, 0.25), |x| x)),
        ("ellipse and circle", conic([0.0, 0.0], [1.0, 0.0], (1.0, 0.5), |x| x), conic([0.0, 0.8], [1.0, 0.0], (0.3, 0.3), |x| x)),
        ("two ellipses", conic([0.0, 0.0], [1.0, 0.0], (1.0, 0.5), |x| x), conic([0.0, 0.8], [1.0, 0.0], (0.6, 0.3), |x| x)),
        ("two circles, crossing", conic([0.0, 0.0], [1.0, 0.0], (1.0, 1.0), |x| x), conic([1.1, 0.0], [1.0, 0.0], (0.4, 0.4), |x| x)),
    ];
    let runs = |f: bool| if f { (-3.0, 3.2) } else { (0.1, 6.3) };
    for (name, a, b) in &pairs {
        let (sa, sb) = (Span::new(a, runs(true)), Span::new(b, runs(false)));
        let n = 2000;
        let mut best = f64::INFINITY;
        for _ in 0..15 {
            let t = Instant::now();
            for _ in 0..n { std::hint::black_box(meet(std::hint::black_box(&sa), &sb, band).is_ok()); }
            best = best.min(t.elapsed().as_secs_f64() / n as f64);
        }
        println!("{name}: {:.2} us, {} points", best * 1e6, meet(&sa, &sb, band).map_or(99, |m| m.points.len()));
        let l = geom_core::lift::Stated(Interval::from_f64);
        let (ia, ib) = (a.fixture_at(l), b.fixture_at(l));
        let i = |r: (f64, f64)| (Interval::from_f64(r.0), Interval::from_f64(r.1));
        let (sa, sb) = (Span::new(&ia, i(runs(true))), Span::new(&ib, i(runs(false))));
        let mut best = f64::INFINITY;
        for _ in 0..8 {
            let t = Instant::now();
            for _ in 0..200 { std::hint::black_box(meet(std::hint::black_box(&sa), &sb, band).is_ok()); }
            best = best.min(t.elapsed().as_secs_f64() / 200.0);
        }
        println!("   at Interval {:.1} us", best * 1e6);
    }
}
