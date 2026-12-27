use geom_core::*;
use rvprobe::*;
use geom::{Curve3, Ellipse, Frame, Ray};
fn edge<T: geom::StoresFoot>(a: f64, b: f64, s: (f64, f64)) -> Edge<T> {
    let k = T::from_f64;
    let z = k(0.0);
    let frame = Frame::new(Point3::new(z, z, z), Vec3::new(z, z, k(1.0)), Vec3::new(k(1.0), z, z));
    Edge { c: Curve3::Ellipse(Ellipse::new(frame, Size::fixture(k(a)), Size::fixture(k(b)))), s: (k(s.0), k(s.1)) }
}
fn main() {
    let (a, b) = (0.35, 0.25);
    // ray pierces the ellipse's plane at the ellipse's point tA and climbs at tilt toward tB
    let (mut boxes, mut bad, mut badmain) = (0, 0, 0);
    for span in [(0.0, core::f64::consts::PI), (-0.4, 2.0), (0.2, 3.0)] {
        for ta in [0.3, 0.5, 0.8, 2.2, 2.8] { for tb in [1.2, 1.6, 2.5, 0.6] { for tilt in [0.05, 0.3, 0.7] { for w in [1e-7, 1e-5, 1e-3, 1e-2] {
            if (ta - tb as f64).abs() < 0.3 || ta < span.0 + 0.05 || ta > span.1 - 0.05 { continue }
            let p = |t: f64| Point3::new(a * t.cos(), b * t.sin(), 0.0);
            let (pa, pb) = (p(ta), p(tb));
            let c = (pb - pa).normalize();
            let d = Vec3::new(c.x, c.y, tilt).normalize();
            let q = pa - d * 1.0;
            fn pt<T: Real>(p: Point3<f64>) -> Point3<T> { p.map(T::from_f64) }
            fn ray<T: geom::StoresFoot>(q: Point3<f64>, d: Vec3<f64>) -> Ray<T> {
                Ray::new(pt(q), geom_core::UnitVec3::along(d.map(T::from_f64)))
            }
            let at_f = |t: f64| q + ray::<f64>(q, d).line().dir.get() * t;
            let m0 = passes(&edge::<f64>(a, b, span), &ray(q, d), at_f(1.0));
            let m1 = passes(&edge::<f64>(a, b, span), &ray(q, d), at_f(1.0 + w));
            let t = Interval::from_bounds(1.0, 1.0 + w);
            let r = ray::<Interval>(q, d);
            let seed = r.line().origin + r.line().dir.get() * t;
            let bx = passes(&edge::<Interval>(a, b, span), &r, seed);
            boxes += 1;
            if bx.0 == P::Clear && m0.0 != P::Clear {
                if bx.2 == 0 { bad += 1; if bad < 15 { println!("span {span:?} tA {ta} tB {tb} tilt {tilt} w {w:e}: box {bx:?} member0 {m0:?} member1 {m1:?}"); } }
                if bx.3 == 0 { badmain += 1 }
            }
        }}}}
    }
    println!("{boxes} boxes; silent clear over a member met: head {bad}, main {badmain}");
}
