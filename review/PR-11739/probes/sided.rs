// Review probe (PR tree only): each curve that reads, checked against the two whole walls by dense sampling.
#![allow(clippy::all, clippy::pedantic, dead_code)]
use super::edge_draw::*;
use super::*;
use geom_brep::{Beside, Meeting};
use geom_core::Tol;
/// Points of a wall: rulings run `l` either way from the axis point beside `at`.
fn points(w: &Wall, at: V, l: f64, n: usize) -> Vec<V> {
    let z = w.z.normalize();
    let (x, y) = UnitVec3::squared(w.z).orthonormal_basis(); let (x, y) = (x.get(), y.get());
    let h0 = (at - w.o).dot(z);
    let mut out = Vec::new();
    for i in 0..n { let u = core::f64::consts::TAU * i as f64 / n as f64; let e = x * u.cos() + y * u.sin();
        for j in 0..=n { let s = -1.0 + 2.0 * j as f64 / n as f64;
            out.push(match w.w {
                W::Pl => { let c = at - z * (at - w.o).dot(z); c + e * (l * (0.5 + 0.5 * s)) }
                W::Cy(r) => w.o + z * (h0 + l * s) + e * r,
                W::Co(a) => { let h = h0 + l * s; w.o + z * h + e * (h * a.tan()) }
                W::Sp(r) => { let t = s * 1.5707963; w.o + (e * t.cos() + z * t.sin()) * r }
                W::To(a, r) => { let t = s * 3.1415926; w.o + e * (a + r * t.cos()) + z * (r * t.sin()) }
            }); } }
    out
}
#[test]
fn sided() {
    let n: u64 = std::env::var("PROBE_N").ok().and_then(|s| s.parse().ok()).unwrap_or(20_000);
    let tol = Tol::witness(); let eps = tol.eps();
    let band = geom_core::Band::linear(tol).unwrap();
    let mut tally = std::collections::BTreeMap::<String, (usize, f64, f64, usize)>::new();
    let mut worst = Vec::new();
    for i in 0..n {
        let c = case(i, None);
        let (a, b) = (c.a.surface(), c.b.surface());
        let near = c.spec.carrier.mid_point(c.spec.t0, c.spec.t1);
        let l = 1.0;
        let h = Vec3::new(l, l, l);
        let reach = geom_brep::ExtentBall::of_box(near - h, near + h);
        let whole = joint_circle(&c.spec);
        let s0 = whole.carrier.eval(whole.t0);
        let beside = Beside { center: s0 + (whole.carrier.mid_point(whole.t0, whole.t1) - s0) * 0.5, line: c.spec.carrier.as_line(), middle: near };
        for (p, q, wp, wq) in [(&a, &b, c.a, c.b), (&b, &a, c.b, c.a)] {
            for s in geom_brep::shared_curves(p, q, &beside, reach, geom_core::test_support::fixture_lever(4.0)) {
                let Ok(Some((curve, meeting))) = s.read(band) else { continue };
                // the curve listed and the curve read
                let (t0, t1) = match &curve { Curve3::Line(_) => { let l = curve.as_line().unwrap(); let t = (near - l.origin).dot(l.dir.get()); (t - 1.0, t + 1.0) } _ => (0.0, 6.2831853) };
                let (off, lo, hi) = truth(&wp, &wq, &curve, t0, t1);
                let listed = (0..=12).map(|i| { let p = curve.eval(t0 + (t1 - t0) * i as f64 / 12.0) - Point3::origin();
                    match s.curve() { Curve3::Line(k) => k.distance(Point3::origin() + p), Curve3::Circle(k) => { let f = k.frame(); let d = Point3::origin() + p - f.origin(); let h = d.dot(f.axis()); ((d - f.axis() * h).norm() - k.radius()).hypot(h) } _ => f64::NAN } }).fold(0.0, f64::max);
                // sides, of either wall against the other
                let mut wrong = 0.0f64;
                if matches!(meeting, Meeting::Sided | Meeting::SidedBeside) {
                    let at = near - Point3::origin();
                    for (one, two) in [(wp, wq), (wq, wp)] {
                        let (mut under, mut over) = (0.0f64, 0.0f64);
                        for x in points(&one, at, l, 90) {
                            if meeting == Meeting::SidedBeside {
                                // on the nappe that the curve is on
                                let cone = if matches!(wp.w, W::Co(_)) { wp } else { wq };
                                let side = |x: V| (x - cone.o).dot(cone.z) > 0.0;
                                if side(x) != side(curve.eval(0.0) - Point3::origin()) { continue }
                            }
                            let d = two.sd(x).0; under = under.max(-d); over = over.max(d);
                        }
                        wrong = wrong.max(under.min(over));
                    }
                }
                let key = format!("{:?} {:?} {}{}", s.kind(), meeting, c.name, if s.as_printed() { " (as printed)" } else { "" });
                let e = tally.entry(key.clone()).or_insert((0, 0.0, 0.0, 0));
                e.0 += 1; e.1 = e.1.max(off / eps); e.2 = e.2.max(wrong / eps);
                if listed > 3.0 * eps { e.3 += 1 }
                let bad_angle = match meeting { Meeting::Crossing => hi < 1e-9, _ => hi > 1e-2 };
                if off > 1.6 * eps || wrong > 2.0 * eps || listed > 3.0 * eps || bad_angle { worst.push(format!("{i} {key} m={:.2e} how={} off={:.2}ε wrong={:.2}ε listed={:.2}ε sin={lo:.1e}..{hi:.1e}", c.m, c.how, off / eps, wrong / eps, listed / eps)); }
            }
        }
    }
    for (k, v) in &tally { println!("{:6} off≤{:.2}ε wrongside≤{:.2}ε listed-elsewhere={}  {k}", v.0, v.1, v.2, v.3); }
    println!("--- {} flagged", worst.len());
    for w in worst.iter().take(60) { println!("{w}"); }
}
