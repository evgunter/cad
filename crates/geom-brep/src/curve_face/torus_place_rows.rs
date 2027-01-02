use geom_core::exact::Dd;
use geom_core::{Band, Interval, Point3, Real as _, Tol, UnitVec3, Vec3};
use test_utils::fuzz::Rng;
use super::line_quadric::line_torus_roots;
use crate::roots::Roots;

type V = [Dd; 3];
fn dot(a: V, b: V) -> Dd { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }

/// The line's height off the tube, every direction read as the unit along what is stored.
fn off(l: &geom::Line<f64>, k: &geom::Line<f64>, r: (f64, f64), t: Dd) -> Dd {
    let v = |v: Vec3<f64>| { let v = [v.x, v.y, v.z].map(Dd::of); let n = dot(v, v).sqrt(); v.map(|x| x / n) };
    let (d, a) = (v(l.dir.get()), v(k.dir.get()));
    let w = [Dd::difference(l.origin.x, k.origin.x), Dd::difference(l.origin.y, k.origin.y), Dd::difference(l.origin.z, k.origin.z)];
    let p: V = core::array::from_fn(|i| w[i] + d[i] * t);
    let h = dot(p, a);
    let u: V = core::array::from_fn(|i| p[i] - a[i] * h);
    let past = dot(u, u).sqrt() - Dd::of(r.0);
    (past * past + h * h).sqrt() - Dd::of(r.1)
}

#[test]
fn zz_measure() {
    let tol = Tol::witness();
    let band = Band::new(tol.eps(), 10.0 * tol.eps()).unwrap();
    let e = tol.eps();
    let lift = |l: &geom::Line<f64>| geom::Line::<Interval> {
        origin: Point3::new(Interval::from_f64(l.origin.x), Interval::from_f64(l.origin.y), Interval::from_f64(l.origin.z)),
        dir: UnitVec3::along({ let d = l.dir.get(); Vec3::new(Interval::from_f64(d.x), Interval::from_f64(d.y), Interval::from_f64(d.z)) }),
    };
    for (kind, big) in [("square", 1.5), ("square", 300.0), ("any", 1.5), ("any", 300.0)] {
        for ratio in [3.0, 30.0, 100.0, 300.0, 3e3, 1e5] {
            let mut rng = Rng::from_seed(7);
            let (mut worst, mut worst_i, mut width, mut miss, mut n, mut refused, mut refused_i, mut quart) = (0.0f64, 0.0f64, 0.0f64, 0, 0, 0, 0, 0);
            let (mut its, mut calls, mut most, mut grow) = (0u64, 0u64, 0u64, 0u64);
            for _ in 0..3000 {
                let mut dir = || Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
                let k = UnitVec3::along(dir());
                let x = UnitVec3::along(k.get().cross(dir()));
                let y = k.get().cross(x.get());
                let (r1, r2) = (big, big / ratio);
                let phi = rng.range(0.0, core::f64::consts::TAU);
                let (s, c) = phi.sin_cos();
                let core = x.get() * c * r1 + y * s * r1;
                // A point in the tube, and a way through it: square to the axis but for a few eps, or any.
                let out = x.get() * c + y * s;
                let aim = core + out * (r2 * rng.range(-0.9, 0.9)) + k.get() * (r2 * rng.range(-0.4, 0.4));
                let way = rng.range(0.0, core::f64::consts::TAU);
                let lift_by = if kind == "square" { e * rng.range(-40.0, 40.0) } else { rng.range(-2.0, 2.0) };
                let d = UnitVec3::along(x.get() * way.cos() + y * way.sin() + k.get() * lift_by);
                let centre = Point3::new(rng.range(-5.0, 5.0), rng.range(-5.0, 5.0), rng.range(-5.0, 5.0));
                let line = geom::Line { origin: centre + aim - d.get() * if rng.range(0.0, 1.0) < 0.5 { 0.0 } else { rng.range(0.0, 2.0 * r1) }, dir: d };
                let torus = geom::Line { origin: centre, dir: k };
                super::torus_place::ZZ.set(0);
                let got = line_torus_roots(line, torus, r1, r2, band);
                let took = super::torus_place::ZZ.get();
                let Ok(Roots::Certified(found)) = got else {
                    if took >= 1000 { refused += 1 } else { quart += 1 }
                    continue;
                };
                calls += found.count() as u64;
                its += took;
                if took > most { most = took; if took > 40 { println!("ZW {took} {ratio} {kind} {line:?} {torus:?} {:?}", found.roots()); } }
                n += 1;
                let mut truth = Vec::new();
                for &t in found.roots() {
                    let f = |t: Dd| off(&line, &torus, (r1, r2), t);
                    // Bracket about the found place.
                    let mut w = 1e-15;
                    while f(Dd::of(t - w)).hi() * f(Dd::of(t + w)).hi() > 0.0 && w < r2 { w *= 2.0; }
                    let (mut a, mut b) = (Dd::of(t - w), Dd::of(t + w));
                    if f(a).hi() * f(b).hi() > 0.0 { worst = f64::INFINITY; continue; }
                    for _ in 0..110 { let m = (a + b) * Dd::of(0.5); if f(m).hi() * f(a).hi() > 0.0 { a = m } else { b = m } }
                    worst = worst.max((a - Dd::of(t)).hi().abs());
                    truth.push(a);
                }
                super::torus_place::ZZ.set(0);
                let got = line_torus_roots(lift(&line), lift(&torus), Interval::from_f64(r1), Interval::from_f64(r2), band);
                grow = grow.max(super::torus_place::ZZ.get() / 1_000_000);
                let Ok(Roots::Certified(held)) = got else { refused_i += 1; continue };
                for &t in &truth {
                    use geom_core::test_support::RawEnds as _;
                    let near = held.roots().iter().map(|h| (h.lo(), h.hi())).find(|&(l, h)| (t - Dd::of(l)).hi() >= 0.0 && (Dd::of(h) - t).hi() >= 0.0);
                    match near { Some((l, h)) => width = width.max(h - l), None => {
                        miss += 1;
                        let d = held.roots().iter().map(|h| (h.lo() - t.hi()).abs().min((h.hi() - t.hi()).abs())).fold(f64::INFINITY, f64::min);
                        worst_i = worst_i.max(d);
                    } }
                }
            }
            println!("ZZ {kind} R {big} R/r {ratio}: rays {n}, quartic refuses {quart}, place refuses {refused}; f64 off {:.2e} = {:.3} eps; Interval refuses {refused_i}, misses {miss} by {:.1e}, width {:.1e}; steps {:.1} a root, most {most}, growth {grow}", worst, worst / e, worst_i, width, its as f64 / calls.max(1) as f64);
        }
    }
}
