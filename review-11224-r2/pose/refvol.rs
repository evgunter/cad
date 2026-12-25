//! Volumes of the operands and of their intersection by lines, reading no
//! kernel section: each solid gives the intervals a line holds in it.
use super::{Kind, Pose};
use geom_core::{Point3, Vec3};
type I = Vec<(f64, f64)>;

fn quad(a: f64, b: f64, c: f64) -> Option<(f64, f64)> {
    let d = b * b - a * c;
    if d <= 0. { return None; }
    let q = -(b + d.sqrt().copysign(b));
    let (x, y) = (q / a, c / q);
    Some((x.min(y), x.max(y)))
}
fn slab(p: f64, d: f64, lo: f64, hi: f64) -> Option<(f64, f64)> {
    if d.abs() < 1e-300 { return (lo <= p && p <= hi).then_some((-1e9, 1e9)); }
    let (a, b) = ((lo - p) / d, (hi - p) / d);
    Some((a.min(b), a.max(b)))
}
fn meet(a: (f64, f64), b: (f64, f64)) -> Option<(f64, f64)> {
    let r = (a.0.max(b.0), a.1.min(b.1));
    (r.0 < r.1).then_some(r)
}
/// Sign changes of `f` between `lo` and `hi`, sampled then bisected: where
/// `f < 0`.
fn below(f: impl Fn(f64) -> f64, lo: f64, hi: f64, n: usize) -> I {
    let at = |i: usize| lo + (hi - lo) * i as f64 / n as f64;
    let mut out = vec![];
    let mut open = None;
    let mut last = f(lo);
    if last < 0. { open = Some(lo); }
    for i in 1..=n {
        let v = f(at(i));
        if (v < 0.) != (last < 0.) {
            let (mut a, mut b) = (at(i - 1), at(i));
            for _ in 0..60 {
                let m = 0.5 * (a + b);
                if (f(m) < 0.) == (last < 0.) { a = m } else { b = m }
            }
            if let Some(o) = open.take() { out.push((o, a)) } else { open = Some(a) }
        }
        last = v;
    }
    if let Some(o) = open { out.push((o, hi)); }
    out
}
fn on(k: Kind, p: Point3<f64>, d: Vec3<f64>) -> I {
    let one = |r: Option<(f64, f64)>| r.into_iter().collect();
    match k {
        Kind::Ball(r) => one(quad(1.0, p.x * d.x + p.y * d.y + p.z * d.z, p.x * p.x + p.y * p.y + p.z * p.z - r * r)),
        Kind::Cyl(r, h) => one((|| {
            let a = d.x * d.x + d.z * d.z;
            let c = p.x * p.x + p.z * p.z - r * r;
            let s = if a < 1e-18 { if c < 0. { (-1e9, 1e9) } else { return None } } else { quad(a, p.x * d.x + p.z * d.z, c)? };
            meet(s, slab(p.y, d.y, -h, h)?)
        })()),
        Kind::Cone(r, h) => {
            // convex: rho <= r(1 - y/h), 0 <= y <= h
            let Some((lo, hi)) = slab(p.y, d.y, 0., h) else { return vec![] };
            let (lo, hi) = (lo.max(-1e4), hi.min(1e4));
            let k = r / h;
            let w = r - k * p.y;
            let a = d.x * d.x + d.z * d.z - k * k * d.y * d.y;
            let b = p.x * d.x + p.z * d.z + w * k * d.y;
            let c = p.x * p.x + p.z * p.z - w * w;
            // a t^2 + 2 b t + c <= 0
            if a > 0. { one(quad(a, b, c).and_then(|s| meet(s, (lo, hi)))) } else {
                match quad(a, b, c) {
                    None => if c < 0. { vec![(lo, hi)] } else { vec![] },
                    Some((x, y)) => [(-1e9, x), (y, 1e9)].into_iter().filter_map(|s| meet(s, (lo, hi))).collect(),
                }
            }
        }
        Kind::Torus(big, r) => {
            let Some((lo, hi)) = quad(1.0, p.x * d.x + p.y * d.y + p.z * d.z, p.x * p.x + p.y * p.y + p.z * p.z - (big + r) * (big + r)) else { return vec![] };
            below(|t| {
                let q = p + d * t;
                let rho = q.x.hypot(q.z) - big;
                rho * rho + q.y * q.y - r * r
            }, lo, hi, 64)
        }
        Kind::LoftCyl => one((|| {
            let a = d.x * d.x + d.y * d.y;
            meet(quad(a, p.x * d.x + p.y * d.y, p.x * p.x + p.y * p.y - 1.)?, slab(p.z, d.z, 0., 1.)?)
        })()),
        Kind::Barrel | Kind::Twist => {
            let Some((lo, hi)) = slab(p.z, d.z, 0., 1.) else { return vec![] };
            let (lo, hi) = (lo.max(-10.), hi.min(10.));
            if lo >= hi { return vec![]; }
            let s = match k { Kind::Barrel => [(1.0, 0.0), (1.3, 0.0), (1.0, 0.0)], _ => [(1.0, 0.0), (1.0, 0.15), (1.0, 0.3)] };
            below(|t| {
                let q = p + d * t;
                let z = q.z;
                let at = [(1. - z) * (1. - 2. * z), 4. * z * (1. - z), z * (2. * z - 1.)];
                let c: Vec<(f64, f64)> = (0..4).map(|i| (0..3).fold((0., 0.), |(x, y), j| {
                    let (h, u): (f64, f64) = s[j];
                    let (sn, cs) = u.sin_cos();
                    let (a, b) = [(-h, -h), (h, -h), (h, h), (-h, h)][i];
                    (x + at[j] * (cs * a - sn * b), y + at[j] * (sn * a + cs * b))
                })).collect();
                (0..4).map(|i| {
                    let ((ax, ay), (bx, by)) = (c[i], c[(i + 1) % 4]);
                    -((bx - ax) * (q.y - ay) - (by - ay) * (q.x - ax))
                }).fold(f64::NEG_INFINITY, f64::max)
            }, lo, hi, 96)
        }
    }
}
fn len(v: &I) -> f64 { v.iter().map(|s| s.1 - s.0).sum() }
fn both(a: &I, b: &I) -> f64 {
    a.iter().flat_map(|x| b.iter().filter_map(|y| meet(*x, *y))).map(|s| s.1 - s.0).sum()
}
/// `[A, B, A ∩ B]`: B's bounding box in B's own frame, by lines along its y
/// (z for a loft, never a partner here).
pub fn parts(p: &Pose) -> [f64; 3] {
    let n: usize = std::env::var("REFN").ok().and_then(|s| s.parse().ok()).unwrap_or(600);
    let (ka, ma) = &p.a;
    let (kb, mb) = &p.b;
    let v = |k: &Kind| match *k {
        Kind::Ball(r) => 4. / 3. * std::f64::consts::PI * r * r * r,
        Kind::Cyl(r, h) => std::f64::consts::PI * r * r * 2. * h,
        Kind::Cone(r, h) => std::f64::consts::PI * r * r * h / 3.,
        Kind::Torus(a, r) => 2. * std::f64::consts::PI.powi(2) * a * r * r,
        Kind::LoftCyl => std::f64::consts::PI,
        Kind::Barrel => (0..=1000).map(|i| { let z = i as f64 / 1000.; let w = 1. + 1.2 * z * (1. - z); 4. * w * w * if i == 0 || i == 1000 { 1. } else if i % 2 == 1 { 4. } else { 2. } }).sum::<f64>() / 3000.,
        Kind::Twist => f64::NAN,
    };
    let inv = |m: &geom_core::Affine3<f64>| {
        let o = m.transform_point(Point3::origin());
        let e = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()].map(|u| m.transform_point(Point3::origin() + u) - o);
        move |q: Point3<f64>| { let w = q - o; Point3::new(w.dot(e[0]), w.dot(e[1]), w.dot(e[2])) }
    };
    let ia = inv(ma);
    let rad = match *kb { Kind::Ball(r) => r, Kind::Cyl(r, _) | Kind::Cone(r, _) => r, Kind::Torus(a, r) => a + r, _ => 2.0 };
    let inner = match *kb { Kind::Torus(a, r) => a - r, _ => 0.0 };
    // polar over the partner's own radius: Gauss in rho with the end
    // singularities smoothed by rho = c - w cos, trapezoid in the angle.
    let (c, w) = (0.5 * (rad + inner), 0.5 * (rad - inner));
    use rayon_free::par;
    let vi = par(n, |i| {
        let th = std::f64::consts::PI * (i as f64 + 0.5) / n as f64;
        let rho = c - w * th.cos();
        let jac = w * th.sin() * std::f64::consts::PI / n as f64 * rho;
        let m = 2 * n;
        (0..m).map(|j| {
            let u = std::f64::consts::TAU * (j as f64 + 0.5) / m as f64;
            let q = Point3::new(rho * u.cos(), 0., rho * u.sin());
            let lb = on(*kb, q, Vec3::unit_y());
            if len(&lb) <= 0. { return 0.; }
            let (g, h) = (mb.transform_point(q), mb.transform_point(q + Vec3::unit_y()));
            let (g, h) = (ia(g), ia(h));
            both(&lb, &on(*ka, g, h - g))
        }).sum::<f64>() * jac * std::f64::consts::TAU / m as f64
    });
    [v(ka), v(kb), vi]
}
mod rayon_free {
    pub fn par(n: usize, f: impl Fn(usize) -> f64) -> f64 { (0..n).map(f).sum() }
}
