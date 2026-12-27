//! Review probes of `topo::releases_along`'s parting of shadows. They print
//! what they find; what is asserted is what should hold.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::disallowed_methods)]

use core::f64::consts::PI;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use std::collections::BTreeMap;
use sweep::test_support::{ball_poled_y, extruded, finished, sketch_at};
use topo::{Body, Release, releases_along};

type P = [f64; 3];
pub trait Lane: topo::props::CertifiedPolicy + geom_core::CertifiedBounds {}
impl Lane for f64 {}
impl Lane for Interval {}
type Done<T> = <T as topo::AtRestPolicy>::Finished;

fn tol() -> Tol { Tol::witness() }
fn band() -> Band { Band::linear(tol()).unwrap() }
fn wide(eps: f64) -> Band { Band::linear_at(tol(), eps).unwrap() }
fn dot(a: P, b: P) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn plus(a: P, b: P, t: f64) -> P { [a[0] + b[0] * t, a[1] + b[1] * t, a[2] + b[2] * t] }
fn cross(p: P, u: P) -> P { [p[1] * u[2] - p[2] * u[1], p[2] * u[0] - p[0] * u[2], p[0] * u[1] - p[1] * u[0]] }
fn unit(a: P) -> P { let n = dot(a, a).sqrt(); [a[0] / n, a[1] / n, a[2] / n] }
fn square_to(p: P) -> [P; 2] {
    let o = if p[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let u = unit(plus(o, p, -dot(o, p)));
    [u, cross(p, u)]
}
/// `x` turned by `t` about the unit `k`.
fn spin(x: P, k: P, t: f64) -> P {
    let (s, c) = t.sin_cos();
    plus(plus(x.map(|v| v * c), cross(k, x), s), k, dot(k, x) * (1.0 - c))
}
fn vec<T: Lane>(p: P) -> Vec3<T> { Vec3::new(p[0], p[1], p[2]).map(T::from_f64) }
fn dir<T: Lane>(p: P) -> UnitVec3<T> { UnitVec3::squared(vec(p)) }
fn say<T: Lane>(r: &Release<T>) -> &'static str {
    match r { Release::Proven => "PROVEN", Release::Refuted(_) => "REFUTED", _ => "OPEN" }
}
fn why<T: Lane>(r: &Release<T>) -> String {
    let k = |u: &topo::Unproven| format!("{u:?}").split(|c: char| !c.is_alphabetic()).next().unwrap().to_owned();
    match r { Release::NotDecided { against, with } => format!("OPEN {}/{}", k(against), k(with)), r => say(r).to_owned() }
}

// ---- Bodies. ----

type Corner = (f64, f64, f64);
fn lp<T: Lane>(c: &[Corner]) -> profile::ProfileLoop<T> {
    bulge_loop(c.iter().map(|&(x, y, b)| (Point2::new(x, y).map(T::from_f64), T::from_f64(b))).collect())
}
fn sharp(c: &[(f64, f64)]) -> Vec<Corner> { c.iter().map(|&(x, y)| (x, y, 0.0)).collect() }
fn disc<T: Lane>(x: f64, y: f64, r: f64) -> profile::ProfileLoop<T> {
    profile::circle(Point2::new(x, y).map(T::from_f64), T::from_f64(r), tol()).unwrap().into()
}
fn drawn<T: Lane>(loops: Vec<profile::ProfileLoop<T>>, z: (f64, f64)) -> Body<T> {
    extruded(sketch_at(T::from_f64(z.0)), loops, T::from_f64(z.1 - z.0), tol())
}
fn turned<T: Lane>(l: profile::ProfileLoop<T>) -> Option<Body<T>> {
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![l]).validate(tol()).ok()?;
    let axis = sweep::RevolveAxis { origin: Point2::new(T::zero(), T::zero()), dir: Vec2::new(T::zero(), T::one()) };
    let made = sweep::revolve(&profile, axis, sweep::Revolution::Full, tol()).ok()?;
    Some(topo::LeafBody::into_body(made.body))
}
fn brick<T: Lane>(b: [(f64, f64); 3]) -> Body<T> { sweep::test_support::brick(b[0], b[1], b[2], tol()) }
fn done<T: Lane>(b: Body<T>) -> Done<T> { finished("a part", b, tol()) }
fn raw<T: Lane>(b: &Done<T>) -> Body<T> { topo::FinishedBody::into_body(b.clone()) }
fn both<T: Lane>(op: &str, a: &Done<T>, b: &Done<T>) -> Option<Done<T>> {
    let r = match op { "+" => topo::union(a, b, tol()), "-" => topo::subtract(a, b, tol()), _ => topo::intersect(a, b, tol()) };
    Some(r.ok()?.body()?.body.clone())
}
fn beside<T: Lane>(parts: Vec<Body<T>>) -> Done<T> {
    let mut parts = parts.into_iter().map(|b| done(b));
    let mut all = raw(&parts.next().unwrap());
    for next in parts { topo::graft_disjoint(&mut all, &next).unwrap(); }
    done(all)
}

// ---- Primitives with the material along a line, exactly. ----

#[derive(Clone, Copy, Debug)]
enum Kind { Brick(f64, f64, f64), Frustum(f64, f64, f64), Tube(f64, f64, f64), Ball(f64), Torus(f64, f64), Ell(f64, f64, f64, f64), Frame(f64, f64, f64, f64), Socket(f64, f64, f64) }
/// Upright along `y` from its own zero, turned by `th` about `k`, put at `c`.
#[derive(Clone, Copy, Debug)]
struct Prim { kind: Kind, k: P, th: f64, c: P }

fn quad(out: &mut Vec<f64>, a: f64, b: f64, c: f64) {
    if a.abs() < 1e-300 { if b != 0.0 { out.push(-c / b); } return; }
    let d = b * b - 4.0 * a * c;
    if d <= 0.0 { return; }
    let s = -(b + d.sqrt().copysign(b)) / 2.0;
    out.push(s / a); if s != 0.0 { out.push(c / s); }
}
impl Prim {
    fn local(&self, x: P) -> P { spin(plus(x, self.c, -1.0), self.k, -self.th) }
    fn holds(&self, x: P) -> bool { self.in_local(self.local(x)) }
    fn in_local(&self, [x, y, z]: P) -> bool {
        let r = x.hypot(z);
        match self.kind {
            Kind::Brick(a, h, b) => x.abs() < a && z.abs() < b && 0.0 < y && y < h,
            Kind::Frustum(a, b, h) => 0.0 < y && y < h && r < a + (b - a) * y / h,
            Kind::Tube(a, b, h) => 0.0 < y && y < h && a < r && r < b,
            Kind::Ball(a) => r * r + y * y < a * a,
            Kind::Torus(a, b) => (r - a).powi(2) + y * y < b * b,
            Kind::Frame(a, b, w, h) => 0.0 < y && y < h && x.abs() < a + w && z.abs() < b + w && (x.abs() > a || z.abs() > b),
            Kind::Socket(a, w, h) => 0.0 < y && y < h && x.abs() < w && z.abs() < w && r > a,
            Kind::Ell(a, b, t, h) => 0.0 < y && y < h && x > 0.0 && z > 0.0 && x < a && z < b && (x < t || z < t),
        }
    }
    fn breaks(&self, o: P, d: P, out: &mut Vec<f64>) {
        let (o, d) = (self.local(o), spin(d, self.k, -self.th));
        let mut plane = |i: usize, at: f64| { if d[i] != 0.0 { out.push((at - o[i]) / d[i]); } };
        let (rr, rd, dd) = (o[0] * o[0] + o[2] * o[2], o[0] * d[0] + o[2] * d[2], d[0] * d[0] + d[2] * d[2]);
        match self.kind {
            Kind::Brick(a, h, b) => { for (i, at) in [(0, -a), (0, a), (1, 0.0), (1, h), (2, -b), (2, b)] { plane(i, at); } }
            Kind::Frustum(a, b, h) => {
                plane(1, 0.0); plane(1, h);
                let k = (b - a) / h; let w = a + k * o[1];
                quad(out, dd - k * k * d[1] * d[1], 2.0 * (rd - k * w * d[1]), rr - w * w);
            }
            Kind::Tube(a, b, h) => { plane(1, 0.0); plane(1, h); for r in [a, b] { quad(out, dd, 2.0 * rd, rr - r * r); } }
            Kind::Ball(a) => quad(out, 1.0, 2.0 * dot(o, d), dot(o, o) - a * a),
            Kind::Ell(a, b, t, h) => { for (i, at) in [(0, 0.0), (0, a), (0, t), (1, 0.0), (1, h), (2, 0.0), (2, b), (2, t)] { plane(i, at); } }
            Kind::Frame(a, b, w, h) => { for (i, at) in [(0, -a), (0, a), (0, a + w), (0, -a - w), (1, 0.0), (1, h), (2, b), (2, -b), (2, b + w), (2, -b - w)] { plane(i, at); } }
            Kind::Socket(a, w, h) => { for (i, at) in [(0, w), (0, -w), (1, 0.0), (1, h), (2, w), (2, -w)] { plane(i, at); } quad(out, dd, 2.0 * rd, rr - a * a); }
            Kind::Torus(a, b) => {
                let g = |t: f64| { let x = plus(o, d, t); (x[0].hypot(x[2]) - a).powi(2) + x[1] * x[1] - b * b };
                let mid = -dot(o, d); let (n, far) = (160, a + b + 0.01);
                // Where it comes near between two samples and is not in at either.
                let step = 2.0 * far / n as f64;
                for i in 1..n { let t = mid - far + step * i as f64; if g(t) >= 0.0 && g(t) <= g(t - step) && g(t) <= g(t + step) { let (mut l, mut h) = (t - step, t + step); for _ in 0..60 { let (x, y) = (l + (h - l) / 3.0, h - (h - l) / 3.0); if g(x) < g(y) { h = y } else { l = x } } let m = 0.5 * (l + h); if g(m) < 0.0 { for s in [-step, step] { let (mut inn, mut out_) = (m, t + s * if (m > t) == (s > 0.0) { 1.0 } else { if m > t { 0.0 } else { 0.0 } }); if g(out_) < 0.0 { continue; } for _ in 0..50 { let q = 0.5 * (inn + out_); if g(q) < 0.0 { inn = q } else { out_ = q } } out.push(inn); } } } }
                let mut last = (mid - far, g(mid - far));
                for i in 1..=n { let t = mid - far + 2.0 * far * i as f64 / n as f64; let v = g(t);
                    if (v < 0.0) != (last.1 < 0.0) { let (mut lo, mut hi) = (last.0, t); for _ in 0..44 { let m = 0.5 * (lo + hi); if (g(m) < 0.0) == (last.1 < 0.0) { lo = m } else { hi = m } } out.push(0.5 * (lo + hi)); }
                    last = (t, v); }
            }
        }
    }
    fn body<T: Lane>(&self) -> Option<Body<T>> {
        let b = match self.kind {
            Kind::Brick(a, h, b) => brick([(-a, a), (0.0, h), (-b, b)]),
            Kind::Frustum(a, b, h) => turned(lp(&sharp(&[(0.0, 0.0), (a, 0.0), (b, h), (0.0, h)])))?,
            Kind::Tube(a, b, h) => turned(lp(&sharp(&[(a, 0.0), (b, 0.0), (b, h), (a, h)])))?,
            Kind::Ball(a) => ball_poled_y(T::from_f64(a), vec([0.0; 3]), tol()),
            Kind::Torus(a, b) => turned(disc(a, 0.0, b))?,
            // Drawn in x and z, up y: x stays, the sketch's y is −z.
            Kind::Ell(a, b, t, h) => upright(vec![lp(&sharp(&[(0.0, 0.0), (0.0, -b), (t, -b), (t, -t), (a, -t), (a, 0.0)]))], h)?,
            Kind::Frame(a, b, w, h) => { let r = |a: f64, b: f64| lp(&sharp(&[(-a, -b), (a, -b), (a, b), (-a, b)])); upright(vec![r(a + w, b + w), r(a, b)], h)? }
            Kind::Socket(a, w, h) => upright(vec![lp(&sharp(&[(-w, -w), (w, -w), (w, w), (-w, w)])), disc(0.0, 0.0, a)], h)?,
        };
        let b = if self.th == 0.0 { b } else { topo::transform_rigid(&b, &RigidMotion::rotation(dir(self.k), T::from_f64(self.th)).unwrap()).ok()? };
        topo::transform_rigid(&b, &RigidMotion::translation(vec(self.c)).unwrap()).ok()
    }
}
fn upright<T: Lane>(loops: Vec<profile::ProfileLoop<T>>, h: f64) -> Option<Body<T>> {
    topo::transform_rigid(&drawn::<T>(loops, (0.0, h)), &RigidMotion::rotation(dir([1.0, 0.0, 0.0]), T::from_f64(-PI / 2.0)).unwrap()).ok()
}
/// The stretches of material along a line, slits under `1e-9` closed.
fn runs(parts: &[(char, Prim)], o: P, d: P) -> Vec<(f64, f64)> {
    let mut t = Vec::new();
    for (_, p) in parts { p.breaks(o, d, &mut t); }
    t.retain(|x| x.is_finite() && x.abs() < 1e6);
    t.sort_by(f64::total_cmp);
    let mut out: Vec<(f64, f64)> = Vec::new();
    for w in t.windows(2) {
        if w[1] - w[0] < 1e-12 { continue; }
        let x = plus(o, d, 0.5 * (w[0] + w[1]));
        let mut is = false;
        for (op, p) in parts { let h = p.holds(x); is = match op { '+' => is || h, '-' => is && !h, _ => is && h }; }
        if !is { continue; }
        match out.last_mut() { Some(l) if w[0] - l.1 < 1e-9 => l.1 = w[1], _ => out.push((w[0], w[1])) }
    }
    out
}
/// The farthest that a doubled line is from one that is not, from below, to a
/// third of `eps`, and no farther than `most` of it: a disc of doubled lines
/// of radius `eps` holds a point of the first grid.
fn overhang(parts: &[(char, Prim)], p: P, far: f64, eps: f64, most: i32) -> f64 {
    let [u, v] = square_to(p);
    let step = 1.25 * eps;
    let n = (far / step) as i32;
    let h = eps / 3.0;
    let mut known = std::collections::HashMap::<(i32, i32), bool>::new();
    let two = |x: f64, y: f64| runs(parts, plus(plus([0.0; 3], u, x), v, y), p).len() > 1;
    let mut best = 0.0_f64;
    for i in -n..=n { for j in -n..=n {
        let (x, y) = ((i as f64 + 0.317) * step, (j as f64 + 0.713) * step);
        if !two(x, y) { continue; }
        let mut fine = |a: i32, b: i32| *known.entry((a, b)).or_insert_with(|| two((a as f64 + 0.37) * h, (b as f64 + 0.29) * h));
        let (ci, cj) = ((x / h).round() as i32, (y / h).round() as i32);
        // The fine points about this one, for where the disc's middle is.
        for di in -3..=3 { for dj in -3..=3 {
            let (a, b) = (ci + di, cj + dj);
            let r = 3 * most;
            let mut near = r * r;
            // Rings outward: stop at the first that is not doubled.
            'out: for q in 0..=r { for w in -q..=q { for (da, db) in [(q, w), (-q, w), (w, q), (w, -q)] {
                let d = da * da + db * db;
                if d < near && !fine(a + da, b + db) { near = d; }
            } } if q * q >= near { break 'out; } }
            best = best.max((f64::from(near).sqrt() - 1.0) * h / eps);
        } }
        if best >= f64::from(most) - 0.4 { return best; }
    } }
    best
}

/// **Parts asked at a wide band**, so that what is within ε can be seen by
/// lines: overhangs, leans and tilts are drawn as parts of ε.
fn wide_draws<T: Lane>(seed: &str, want: usize, joined: bool) {
    let mut rng = test_utils::fuzz::start(seed);
    let mut tally = BTreeMap::<String, (usize, f64)>::new();
    let (mut n, mut wrong) = (0, 0);
    while n < want {
        let eps = [0.002, 0.004][rng.below(2) as usize];
        let count = 2 + rng.below(3) as usize;
        let mut parts: Vec<(char, Prim)> = Vec::new();
        let nested = seed.contains("nested");
        let part = if nested { [0.1, 0.3, 0.6, 1.0][rng.below(4) as usize] } else { 1.0 };
        let small = |rng: &mut test_utils::fuzz::Rng| part * match rng.below(3) { 0 => 0.0, 1 => rng.range(-1.2, 1.2), _ => rng.range(-0.3, 0.3) };
        if nested {
            // One about another, each some part of ε under or over the next.
            let round = rng.below(2) == 0;
            let (mut a, mut b) = (0.25, if round { 0.25 } else { 0.3 });
            let hs: Vec<f64> = (0..4).map(|_| rng.below(4) as f64 * 0.45).collect();
            for i in 0..count {
                let h = 0.25;
                let s = [small(&mut rng), small(&mut rng), small(&mut rng), small(&mut rng), small(&mut rng), small(&mut rng), small(&mut rng)].map(|x| x * eps);
                let kind = if i == 0 { if round { Kind::Frustum(a, a + s[0], h) } else { Kind::Brick(a, h, b) } }
                    else if round && i + 1 == count && rng.below(2) == 0 { Kind::Socket(a, 1.2, h) }
                    else if round { let k = Kind::Tube(a, a + 0.25, h); a += 0.25; b = a; k }
                    else { let k = Kind::Frame(a, b, 0.25, h); a += 0.25; b += 0.25; k };
                a += s[1]; b += if round { s[1] } else { s[2] };
                let q = rng.range(0.0, 2.0 * PI);
                let th = if rng.below(2) == 0 { s[5] * 2.0 } else { 0.0 };
                parts.push(('+', Prim { kind, k: [q.cos(), 0.0, q.sin()], th, c: [s[3], hs[i] + 0.01 * i as f64, s[4]] }));
            }
        } else { for level in 0..count {
            let lattice = |rng: &mut test_utils::fuzz::Rng| (rng.below(5) as f64 - 2.0) * 0.3;
            let size = |rng: &mut test_utils::fuzz::Rng| [0.3, 0.3, 0.6][rng.below(3) as usize];
            let (a, b) = (size(&mut rng) + small(&mut rng) * eps, size(&mut rng) + small(&mut rng) * eps);
            let h = if joined { rng.range(0.2, 0.7) } else { rng.range(0.15, 0.34) };
            let kind = match rng.below(9) {
                0 | 1 => Kind::Brick(a, h, b), 2 | 3 => Kind::Frustum(a, a + small(&mut rng) * eps, h), 4 => Kind::Frustum(a, b, h),
                5 => Kind::Tube(a, a + 0.3, h), 6 => Kind::Ball(a), 7 => Kind::Torus(a + 0.3, 0.3), _ => Kind::Ell(a + 0.3, b + 0.3, 0.3, h) };
            let round = matches!(kind, Kind::Ball(_) | Kind::Torus(..));
            let y = level as f64 * 0.42 + rng.range(0.0, 0.1) + if round { 0.2 } else { 0.0 };
            let c = if rng.below(3) != 0 { [small(&mut rng) * eps, y, small(&mut rng) * eps] } else { [lattice(&mut rng) + small(&mut rng) * eps, y, lattice(&mut rng) + small(&mut rng) * eps] };
            let q = rng.range(0.0, 2.0 * PI);
            let (k, th) = if rng.below(3) == 0 { ([q.cos(), 0.0, q.sin()], small(&mut rng) * eps) } else { ([1.0, 0.0, 0.0], 0.0) };
            let op = if joined && level > 0 && rng.below(3) == 0 { '-' } else { '+' };
            parts.push((op, Prim { kind, k, th, c }));
        } }
        let made = std::panic::catch_unwind(|| {
            let bodies: Option<Vec<_>> = parts.iter().map(|(_, p)| p.body::<T>()).collect();
            let bodies = bodies?;
            if !joined { return Some(beside(bodies)); }
            let mut all = done(bodies[0].clone());
            for ((op, _), b) in parts.iter().zip(&bodies).skip(1) { all = both::<T>(if *op == '+' { "+" } else { "-" }, &all, &done(b.clone()))?; }
            Some(all)
        });
        let Ok(Some(body)) = made else { *tally.entry("not built".into()).or_default() = (tally.get("not built").map_or(1, |x| x.0 + 1), 0.0); n += 1; continue };
        n += 1;
        for _ in 0..2 {
            let q = rng.range(0.0, 2.0 * PI);
            let by = match rng.below(4) { 0 => 0.0, 1 | 2 => small(&mut rng) * eps * 0.7, _ => if nested { 0.0 } else { rng.range(0.0, 1.5) } };
            let p = unit([by * q.cos(), 1.0, by * q.sin()]);
            let r = releases_along(&body, dir(p), wide(eps), tol());
            let back = releases_along(&body, dir(p.map(|x| -x)), wide(eps), tol());
            let name = || format!("eps {eps} p {p:?} {parts:?}");
            if say(&r) != say(&back) { println!("BACK {} {} {}", why(&r), why(&back), name()); }
            let far = 1.9;
            let mut worst = 0.0;
            match &r {
                Release::Refuted(f) => {
                    let mid = |x: T| 0.5 * (x.lo() + x.hi());
                    let at = |x: Point3<T>| [mid(x.x), mid(x.y), mid(x.z)];
                    let (from, to, gap, reach) = (at(f.from), at(f.to), mid(f.gap), mid(f.reach));
                    let m = plus(from, p, gap / 2.0);
                    let mut bad = |what: String| { wrong += 1; println!("WRONG {what}: {f:?} {}", name()); };
                    let line = runs(&parts, m, p);
                    if !line.iter().any(|x| (x.1 + gap / 2.0).abs() < 0.05 * eps) || !line.iter().any(|x| (x.0 - gap / 2.0).abs() < 0.05 * eps) || line.iter().any(|x| x.0 < gap / 2.0 - 0.05 * eps && x.1 > -gap / 2.0 + 0.05 * eps) { bad(format!("ends {line:?}")); }
                    if gap <= wide(eps).escalate() || reach <= wide(eps).escalate() || dot(plus(to, from, -1.0), p) - gap > 1e-6 { bad("size".into()); }
                    let [u, v] = square_to(p);
                    for k in 0..48 { for part in [0.999, 0.7, 0.35] { let t = k as f64 * PI / 24.0;
                        let q = plus(plus(m, u, reach * part * t.cos()), v, reach * part * t.sin());
                        if runs(&parts, q, p).len() < 2 { bad(format!("reach at {k} {part}")); break; } } }
                }
                Release::Proven => { worst = overhang(&parts, p, far, eps, 3); if worst > 1.0 { wrong += 1; println!("WRONG proven, {worst} eps: {}", name()); } }
                Release::NotDecided { .. } => worst = overhang(&parts, p, far, 6.0 * eps, 3) * 6.0,
            }
            let kind = match &r { Release::NotDecided { .. } => format!("{} {}", why(&r), if worst == 0.0 { "releases" } else if worst > 10.0 { "MISSED" } else { "between" }), _ => say(&r).to_owned() };
            if kind.ends_with("MISSED") { println!("MISSED {worst}: {}", name()); }
            let e = tally.entry(kind).or_default(); e.0 += 1; e.1 = e.1.max(worst);
        }
    }
    println!("{seed}: {n} parts, wrong {wrong}: {tally:#?}");
    assert_eq!(wrong, 0);
}
fn draws() -> usize { std::env::var("DRAWS").ok().and_then(|x| x.parse().ok()).unwrap_or(60) }
#[test] fn wide_solids_f64() { wide_draws::<f64>("outline_wide_solids", draws(), false); }
#[test] fn wide_joined_f64() { wide_draws::<f64>("outline_wide_joined", draws(), true); }
#[test] fn wide_nested_f64() { wide_draws::<f64>("outline_wide_nested", draws(), false); }
#[test] fn wide_nested_interval() { wide_draws::<Interval>("outline_wide_nested", draws() / 4, false); }
#[test] fn wide_solids_interval() { wide_draws::<Interval>("outline_wide_solids", draws() / 4, false); }

// ---- What is left undecided, or missed. ----

fn show<T: Lane>(name: &str, b: &Done<T>, p: P) -> String {
    let t = std::time::Instant::now();
    let r = releases_along(b, dir(p), band(), tol());
    let took = t.elapsed();
    let said = match &r { Release::NotDecided { .. } => format!("{r:?}"), Release::Refuted(u) => format!("REFUTED gap {:?} reach {:?}", u.gap, u.reach), _ => "PROVEN".into() };
    println!("{name} ({} faces) along {p:?}: {said} {took:?}", b.face_views().count());
    why(&r)
}
const Z: P = [0.0, 0.0, 1.0];
/// A rounded rectangle, `r` at its corners.
fn rounded(a: f64, b: f64, r: f64) -> Vec<Corner> {
    let q = (PI / 8.0).tan();
    vec![(a - r, -b, q), (a, -b + r, 0.0), (a, b - r, q), (a - r, b, 0.0), (-a + r, b, q), (-a, b - r, 0.0), (-a, -b + r, q), (-a + r, -b, 0.0)]
}
fn through<T: Lane>(boss: &[Corner]) -> Done<T> {
    both::<T>("+", &done(brick::<T>([(-1.0, 1.0), (-1.0, 1.0), (0.0, 0.3)])), &done(drawn::<T>(vec![lp(boss)], (-0.5, 0.8)))).expect("the boss joins")
}
/// Convex bosses on both sides of a plate, and pockets in both.
fn convex_steps<T: Lane>() {
    let boss = [("a square boss", sharp(&[(-0.4, -0.3), (0.4, -0.3), (0.4, 0.3), (-0.4, 0.3)])), ("a rounded square boss", rounded(0.4, 0.3, 0.1)),
        ("a D boss", vec![(-0.4, -0.3, 0.0), (0.1, -0.3, 1.0), (0.1, 0.3, 0.0), (-0.4, 0.3, 0.0)]), ("a stadium boss", vec![(-0.3, -0.2, 0.0), (0.3, -0.2, 1.0), (0.3, 0.2, 0.0), (-0.3, 0.2, 1.0)]), ("a round boss", vec![(-0.3, 0.0, 1.0), (0.3, 0.0, 1.0)])];
    for (name, c) in &boss { show::<T>(name, &through::<T>(c), Z); }
    // Pockets in the top and in the bottom.
    let block = done(brick::<T>([(-1.0, 1.0), (-1.0, 1.0), (0.0, 1.0)]));
    for (name, c) in &boss {
        let top = both::<T>("-", &block, &done(drawn::<T>(vec![lp(c)], (0.7, 1.5)))).unwrap();
        let b = both::<T>("-", &top, &done(drawn::<T>(vec![lp(c)], (-0.5, 0.3)))).unwrap();
        show::<T>(&format!("pockets both sides, {name}"), &b, Z);
    }
}
#[test] fn convex_steps_f64() { convex_steps::<f64>(); }
#[test] fn convex_steps_interval() { convex_steps::<Interval>(); }

/// Shadows that overlap in a thin lens.
#[test]
fn thin_lenses() {
    let ngon = |n: usize, x: f64| { sharp(&(0..n).map(|k| { let t = (k as f64 + 0.3) * 2.0 * PI / n as f64; (x + t.cos(), t.sin()) }).collect::<Vec<_>>()) };
    for lens in [0.02, 0.05, 0.1, 0.2, 0.4] {
        let two = |a: Vec<profile::ProfileLoop<f64>>, b: Vec<profile::ProfileLoop<f64>>| beside(vec![drawn(a, (0.0, 0.4)), drawn(b, (0.8, 1.2))]);
        show::<f64>(&format!("discs, lens {lens}"), &two(vec![disc(0.0, 0.0, 1.0)], vec![disc(2.0 - lens, 0.0, 1.0)]), Z);
        for n in [12, 40, 60, 80, 200] { show::<f64>(&format!("{n}-gons, lens {lens}"), &two(vec![lp(&ngon(n, 0.0))], vec![lp(&ngon(n, 2.0 - lens))]), Z); }
    }
    // One solid: two flanges on a frame.
    let frame = done(drawn::<f64>(vec![lp(&sharp(&[(-0.2, -1.4), (0.2, -1.4), (0.2, -0.9), (-0.2, -0.9)]))], (0.0, 1.2)));
    let low = done(drawn::<f64>(vec![disc(-0.95, -0.9, 1.0)], (0.0, 0.4)));
    let high = done(drawn::<f64>(vec![disc(0.95, -0.9, 1.0)], (0.8, 1.2)));
    let b = both::<f64>("+", &frame, &low).and_then(|b| both::<f64>("+", &b, &high));
    if let Some(b) = b { show::<f64>("two round flanges on a post", &b, Z); }
}

/// An arch that ends upright, with a post through its crown.
#[test]
fn an_arch_that_ends_upright() {
    for (name, turn) in [("half a turn", PI), ("170 degrees", PI * 17.0 / 18.0)] {
        let (s, c) = (turn / 2.0).sin_cos();
        let b = (turn / 4.0).tan();
        let ring = |r: f64| (r * s, r * c);
        let ((x1, y1), (x0, y0)) = (ring(1.0), ring(0.8));
        let arch = done(drawn::<f64>(vec![lp(&[(x1, y1, b), (-x1, y1, 0.0), (-x0, y0, -b), (x0, y0, 0.0)])], (-1.0, 1.0)));
        let post = done(brick::<f64>([(-0.2, 0.25), (0.3, 1.5), (-0.3, 0.35)]));
        let all = both::<f64>("+", &arch, &post).expect("joins");
        show::<f64>(name, &all, [0.0, 1.0, 0.0]);
        for k in 0..6 {
            let m = RigidMotion::rotation(dir([0.3, 0.2, 1.0]), 0.3 + 0.4 * k as f64).unwrap();
            let moved = done::<f64>(topo::transform_rigid(&raw::<f64>(&all), &m).unwrap());
            let q = m.turn(dir([0.0, 1.0, 0.0]));
            println!("  {name}, turned {k}: {}", why(&releases_along(&moved, q, band(), tol())));
        }
    }
}

/// As `thin_lenses`, with the lens away from where either outline starts.
#[test]
fn lenses_far_round() {
    for n in [8usize, 24, 48, 100, 200, 400] { for (k, at) in [(0, 100.0_f64), (1, 200.0), (2, 290.0)] {
        for lens in [0.01, 0.03, 0.1] {
            let a = at.to_radians();
            // A side of each square to the way between them, so the overlap is `lens` deep.
            let half = PI / n as f64;
            let ngon = |x: f64, y: f64| (0..n).map(|k| { let t = 2.0 * PI * k as f64 / n as f64; (x + t.cos(), y + t.sin()) }).collect::<Vec<_>>();
            let _ = k;
            let d = 2.0 * half.cos() - lens;
            let turn = (a / (2.0 * half)).floor() * 2.0 * half + half;
            let b = beside(vec![drawn::<f64>(vec![lp(&sharp(&ngon(0.0, 0.0)))], (0.0, 0.4)), drawn(vec![lp(&sharp(&ngon(d * turn.cos(), d * turn.sin())))], (0.8, 1.2))]);
            let r = releases_along(&b, dir(Z), band(), tol());
            println!("{n}-gons, lens {lens} deep at {at}: {}", why(&r));
        }
    } }
}

/// The cone faces whose apex is by `y = at` put on one record.
fn cones_on_one(part: &Done<f64>, at: f64) -> Result<Done<f64>, String> {
    use topo::construction::{Construct as _, Rechart, Redescription};
    let faces: Vec<_> = part.face_views().filter(|f| matches!(f.surface(), Ok(geom::Surface::Cone { frame, .. }) if (frame.origin().y - at).abs() < 1e-3)).map(|f| (f.key(), f.sense())).collect();
    let key = part.get_face(faces[0].0).unwrap().surface;
    let mut body: Body<f64> = raw::<f64>(part);
    for (face, sense) in faces.iter().filter(|f| part.get_face(f.0).unwrap().surface != key) {
        let mut why = String::new();
        let mut ok = false;
        for flip in [false, true] {
            let charts = vec![Rechart::shared(key, *face, geom_brep::FaceSense::of_same_sense(sense.same_sense() != flip))];
            let mut next = body.clone();
            match next.carried_redescriptions(&charts).map_err(|e| format!("{e:?}")).and_then(|specs| next.set_face_surfaces_describing(charts, &Redescription::keeping_curves(specs), tol()).map_err(|e| format!("{e:?}"))) {
                Ok(_) => { body = next; ok = true; break; }
                Err(e) => why = e,
            }
        }
        if !ok { return Err(why); }
    }
    std::panic::catch_unwind(|| done(body)).map_err(|_| "does not finish".to_owned())
}

/// **Two slits thinner than K·ε at either end of a wafer**, each between the
/// two nappes of one flat cone: the setting aside of a surface near its end.
#[test]
fn a_wafer_between_two_slits() {
    for (h, i, w, bands) in [(0.11, 0.25, 0.85, vec![wide(0.02)]), (0.03, 0.3, 1.0, vec![wide(0.01)]), (0.015, 0.3, 3.0, vec![wide(0.01)]), (0.004, 0.3, 2.0, vec![wide(0.002)])] {
        let c = if h > 0.1 { 0.09 } else { 1.2 * h };
        let l = [(0.0, -1.0), (w, -1.0), (w, -w * h), (i, -i * h), (i, -c), (0.1, -c), (0.1, c), (i, c), (i, i * h), (w, w * h), (w, 1.0 - w * h), (i, 1.0 - i * h), (i, 1.0 - c), (0.1, 1.0 - c), (0.1, 1.0 + c), (i, 1.0 + c), (i, 1.0 + i * h), (w, 1.0 + w * h), (w, 2.0), (0.0, 2.0)];
        let made = std::panic::catch_unwind(|| turned::<f64>(lp(&sharp(&l))).map(done));
        let Ok(Some(part)) = made else { println!("h {h}: not built"); continue };
        println!("h {h}: {} solids", part.solids().count());
        for b in &bands { println!("  apart, eps {}: {}", b.zero(), why(&releases_along(&part, dir([0.0, 1.0, 0.0]), *b, tol()))); }
        match cones_on_one(&part, 0.0).and_then(|p| cones_on_one(&p, 1.0)) {
            Ok(part) => for b in &bands { println!("  one record, eps {}: {:?}", b.zero(), releases_along(&part, dir([0.0, 1.0, 0.0]), *b, tol())); },
            Err(why) => println!("  no one record: {why}"),
        }
    }
}

/// The reason given where walls within ε add up past it.
#[test]
fn reasons_of_small_walls() {
    let e = band().zero();
    let holes = |n: usize| { let mut l = vec![lp::<f64>(&sharp(&[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]))]; for (x, y) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].into_iter().take(n) { l.push(disc(x, y, 0.2)); } done(drawn(l, (0.0, 1.0))) };
    for n in 1..=4 { for by in [0.04, 0.1, 0.15, 0.3, 0.9] { let p = unit([by * e, 0.0, 1.0]); println!("{n} holes askew by {by}: {:?}", releases_along(&holes(n), dir(p), band(), tol())); } }
}

/// Times of what is large.
#[test]
fn outline_times() {
    let big: usize = std::env::var("BIG").ok().and_then(|x| x.parse().ok()).unwrap_or(10);
    let grid = |n: usize| (0..n * n).map(move |k| ((k % n) as f64 + 0.5, (k / n) as f64 + 0.5)).collect::<Vec<_>>();
    for n in [big, 2 * big] {
        let square = |s: f64| sharp(&[(0.0, 0.0), (s, 0.0), (s, s), (0.0, s)]);
        let plate = |hole: &dyn Fn(f64, f64) -> profile::ProfileLoop<f64>| { let mut l = vec![lp::<f64>(&square(n as f64))]; l.extend(grid(n).into_iter().map(|(x, y)| hole(x, y))); drawn(l, (0.0, 0.5)) };
        let ell = |x: f64, y: f64, s: f64| lp::<f64>(&sharp(&[(x - s, y - s), (x + s, y - s), (x + s, y), (x, y), (x, y + s), (x - s, y + s)]));
        let kinds: [(&str, Box<dyn Fn(f64, f64) -> profile::ProfileLoop<f64>>, Box<dyn Fn(f64, f64) -> profile::ProfileLoop<f64>>); 3] = [
            ("round pins", Box::new(|x, y| disc(x, y, 0.3)), Box::new(|x, y| disc(x, y, 0.28))),
            ("square pins", Box::new(|x, y| lp(&sharp(&[(x - 0.3, y - 0.3), (x + 0.3, y - 0.3), (x + 0.3, y + 0.3), (x - 0.3, y + 0.3)]))), Box::new(|x, y| lp(&sharp(&[(x - 0.29, y - 0.29), (x + 0.29, y - 0.29), (x + 0.29, y + 0.29), (x - 0.29, y + 0.29)])))),
            ("L pins", Box::new(move |x, y| { ell(x, y, 0.3) }), Box::new(move |x, y| ell(x - 0.01, y - 0.01, 0.28)))];
        for (name, hole, pin) in &kinds {
            let mut parts = vec![plate(&**hole)];
            parts.extend(grid(n).into_iter().map(|(x, y)| drawn(vec![pin(x, y)], (-0.5, 1.0))));
            let t = std::time::Instant::now();
            let b = beside(parts);
            println!("{name} {n}x{n} built {:?}", t.elapsed());
            for p in [Z, unit([0.01, 0.005, 1.0]), unit([0.2, 0.1, 1.0]), [1.0, 0.0, 0.0], unit([0.7, 0.4, 0.3])] { show::<f64>(name, &b, p); }
        }
        let m = n * n * 2;
        let ngon = |r: f64| (0..m).map(|k| { let t = (k as f64 + 0.3) * 2.0 * PI / m as f64; (r * t.cos(), 0.7 * r * t.sin()) }).collect::<Vec<_>>();
        let b = beside(vec![drawn::<f64>(vec![lp(&sharp(&[(-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (-3.0, 3.0)])), lp(&sharp(&ngon(1.0)))], (0.0, 0.5)), drawn(vec![lp(&sharp(&ngon(0.999999)))], (-0.5, 1.0))]);
        for p in [Z, unit([0.2, 0.1, 1.0]), [1.0, 0.0, 0.0]] { show::<f64>(&format!("{m}-gon pin"), &b, p); }
        // A sliver of an overlap that no line finds soon: every crossing is tried.
        let e = band().zero();
        let b = beside(vec![drawn::<f64>(vec![lp(&sharp(&ngon(1.0)))], (0.0, 0.5)), drawn(vec![lp(&sharp(&ngon(0.7))), ], (1.0, 1.5))]);
        show::<f64>(&format!("{m}-gon over another"), &b, Z);
        let teeth: Vec<(f64, f64)> = { let mut v = vec![(0.0, -1.0), (m as f64, -1.0)]; for k in (0..m).rev() { let x = k as f64; let by = 0.2 * e / m as f64; v.extend([(x + 0.8 + by, 1.0), (x + 0.8, 0.0), (x + 0.3, 0.0), (x + 0.3 + by, 1.0)]); } v.push((0.0, 1.0)); v };
        let b = done(drawn::<f64>(vec![lp(&sharp(&teeth))], (0.0, 1.0)));
        show::<f64>("walls that lean a little", &b, [0.0, 1.0, 0.0]);
        show::<f64>("the same askew", &b, unit([0.1, 1.0, 0.05]));
    }
}

/// How a part is made changes nothing: one rounded box by drawing, by
/// turning, by boolean and by fillets, moved about.
#[test]
fn made_and_moved() {
    let y: P = [0.0, 1.0, 0.0];
    let mut parts: Vec<(&str, Done<f64>, P)> = Vec::new();
    let cube = || done(brick::<f64>([(-0.5, 0.5), (-0.4, 0.4), (0.0, 0.6)]));
    let rounds = |which: &dyn Fn(P, P) -> bool, r: f64| {
        let b = cube();
        let at = |v| { let x = b.vertex_points().find(|(k, _)| *k == v).unwrap().1; [x.x, x.y, x.z] };
        let edges: Vec<_> = b.edges().map(|(k, _)| k).filter(|&e| { let (p, q) = b.edge_vertices(e).unwrap(); which(at(p), at(q)) }).collect();
        sweep::blend::fillet_edges(&b, &edges, r, tol()).map(|x| x.body).ok()
    };
    if let Some(b) = rounds(&|_, _| true, 0.1) { parts.push(("a box rounded all over", b, Z)); }
    if let Some(b) = rounds(&|p, q| (p[2] - q[2]).abs() > 0.1, 0.1) { parts.push(("a box with upright rounds", b, Z)); }
    if let Some(b) = rounds(&|p, q| p[2] > 0.5 && q[2] > 0.5, 0.1) { parts.push(("a box with its top rounded", b, Z)); }
    if let Some(b) = rounds(&|p, q| p[2] == q[2], 0.1) { parts.push(("a box with top and bottom rounded", b, Z)); }
    parts.push(("a square boss through", through::<f64>(&sharp(&[(-0.4, -0.3), (0.4, -0.3), (0.4, 0.3), (-0.4, 0.3)])), Z));
    parts.push(("a round boss through", through::<f64>(&[(-0.3, 0.0, 1.0), (0.3, 0.0, 1.0)]), Z));
    parts.push(("a mushroom", done(turned::<f64>(lp(&sharp(&[(0.0, -1.0), (0.4, -1.0), (0.4, 0.3), (1.0, 0.3), (1.0, 0.8), (0.0, 0.8)]))).unwrap()), y));
    parts.push(("a mushroom across", done(turned::<f64>(lp(&sharp(&[(0.0, -1.0), (0.4, -1.0), (0.4, 0.3), (1.0, 0.3), (1.0, 0.8), (0.0, 0.8)]))).unwrap()), [1.0, 0.0, 0.0]));
    parts.push(("a shaft", done(turned::<f64>(lp(&sharp(&[(0.0, -1.0), (0.3, -1.0), (0.3, -0.6), (0.6, -0.6), (0.6, 0.0), (1.0, 0.0), (1.0, 0.3), (0.5, 0.3), (0.5, 0.8), (0.0, 0.8)]))).unwrap()), y));
    parts.push(("a half round bar", done(drawn::<f64>(vec![lp(&[(-1.0, 0.0, 0.0), (1.0, 0.0, 1.0)])], (0.0, 1.0))), y));
    parts.push(("a slab with half round ends", done(drawn::<f64>(vec![lp(&[(-1.0, -0.3, 0.0), (1.0, -0.3, 1.0), (1.0, 0.3, 0.0), (-1.0, 0.3, 1.0)])], (0.0, 1.0))), y));
    parts.push(("a half round groove", done(drawn::<f64>(vec![lp(&[(-1.0, -1.0, 0.0), (1.0, -1.0, 0.0), (1.0, 0.0, 0.0), (0.5, 0.0, -1.0), (-0.5, 0.0, 0.0), (-1.0, 0.0, 0.0)])], (0.0, 1.0))), y));
    for (name, b, p) in &parts {
        let mut said = BTreeMap::<String, usize>::new();
        println!("{name}: {}", why(&releases_along(b, dir(*p), band(), tol())));
        for k in 0..12 { for far in [0.0, 3.0, 300.0] {
            let m = RigidMotion::rotation(dir([0.3, 0.2 * k as f64, 1.0]), 0.3 + 0.4 * k as f64).unwrap();
            let r = topo::transform_rigid(&raw::<f64>(b), &m).and_then(|x| topo::transform_rigid(&x, &RigidMotion::translation(vec([far, -far, 0.3 * far])).unwrap()));
            let Ok(moved) = r else { continue };
            *said.entry(format!("{} at {far}", why(&releases_along(&done::<f64>(moved), m.turn(dir(*p)), band(), tol())))).or_default() += 1;
        } }
        println!("   moved: {said:?}");
    }
}

/// The author's rows, for the mutants.
#[path = "a_body_releases_along_a_pull.rs"]
mod rows;

/// Shafts pulled across, turned about in space with their pull, and which
/// two faces were not parted.
#[test]
fn across_and_turned() {
    let shaft: &[(f64, f64)] = &[(0.0, -1.0), (0.3, -1.0), (0.3, -0.6), (0.6, -0.6), (0.6, 0.0), (0.0, 0.0)];
    let part = done(turned::<f64>(lp(&sharp(shaft))).unwrap());
    let kinds = |b: &Done<f64>, r: &Release<f64>| match r { Release::NotDecided { against: topo::Unproven::Several { faces }, .. } => format!("{:?}", faces.map(|f| b.face(f).unwrap().surface().unwrap().kind())), r => why(r) };
    let two = beside(vec![brick::<f64>([(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)]), brick([(1.5, 2.5), (0.2, 0.8), (0.0, 1.0)])]);
    let rods = beside(vec![drawn::<f64>(vec![disc(0.0, 0.0, 0.5)], (0.0, 1.0)), drawn(vec![disc(0.0, 0.0, 0.4)], (1.5, 2.5))]);
    let balls = beside(vec![ball_poled_y::<f64>(0.5, vec([0.0; 3]), tol()), ball_poled_y(0.4, vec([1.0, 0.0, 0.0]), tol())]);
    let mushroom = done(turned::<f64>(lp(&sharp(&[(0.0, -1.0), (0.4, -1.0), (0.4, 0.3), (1.0, 0.3), (1.0, 0.8), (0.0, 0.8)]))).unwrap());
    let cube = done(brick::<f64>([(-0.5, 0.5), (-0.4, 0.4), (0.0, 0.6)]));
    let edges: Vec<_> = cube.edges().map(|(k, _)| k).collect();
    let round = sweep::blend::fillet_edges(&cube, &edges, 0.1, tol()).unwrap().body;
    for (name, b, p) in [("a shaft across", &part, [1.0, 0.0, 0.0]), ("a mushroom across", &mushroom, [1.0, 0.0, 0.0]), ("a box rounded all over", &round, Z), ("two rods end to end, across", &rods, [1.0, 0.0, 0.0]), ("two boxes", &two, Z), ("two balls", &balls, Z)] {
        for turn in [1e-3, 0.1, 0.7] { let mut said = BTreeMap::<String, usize>::new();
            for k in 0..10 { let m = RigidMotion::rotation(dir([0.3, 0.2 * k as f64, 1.0]), turn).unwrap();
                let moved = done::<f64>(topo::transform_rigid(&raw::<f64>(b), &m).unwrap());
                let r = releases_along(&moved, m.turn(dir(p)), band(), tol());
                if k == 0 { if let Release::NotDecided { against: topo::Unproven::Several { faces }, .. } = &r { for f in faces { let c = moved.face_cover(*f, band()).unwrap(); let back = |x: Point3<f64>| [x.x, x.y, x.z]; println!("   {name} {turn}: {:?}", back(c.ball().0)); } } }
                *said.entry(kinds(&moved, &r)).or_default() += 1; }
            println!("{name} turned by {turn}: {said:?}"); }
    }
    for (name, b, p, axis) in [("a shaft of two rods, across", &part, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), ("two boxes", &two, Z, [1.0, 0.0, 0.0]), ("two rods end to end, across", &rods, [1.0, 0.0, 0.0], Z), ("two balls", &balls, Z, [1.0, 0.0, 0.0])] {
        let mut said = BTreeMap::<String, usize>::new();
        println!("{name}: as drawn {}", why(&releases_along(b, dir(p), band(), tol())));
        for k in 0..16 { let t = k as f64 * 0.37; let q = spin(p, axis, t); let r = releases_along(b, dir(q), band(), tol()); *said.entry(format!("pull turned: {}", kinds(b, &r))).or_default() += 1;
            let m = RigidMotion::rotation(dir(p), t + 0.2).unwrap();
            let moved = done::<f64>(topo::transform_rigid(&raw::<f64>(b), &m).unwrap());
            let r = releases_along(&moved, dir(p), band(), tol()); *said.entry(format!("turned about its pull: {}", kinds(&moved, &r))).or_default() += 1; }
        println!("   {said:?}");
    }
}

/// Drawn solids at the ambient band, off every lattice by plain amounts, and
/// held to lines followed exactly; moved bodies beside the drawn ones.
fn plain_draws<T: Lane>(seed: &str, want: usize, joined: bool) {
    let mut rng = test_utils::fuzz::start(seed);
    let mut tally = BTreeMap::<String, usize>::new();
    let mut wrong = 0;
    let mut say_so = |k: String| *tally.entry(k).or_default() += 1;
    for _ in 0..want {
        let mut parts: Vec<(char, Prim)> = Vec::new();
        for i in 0..2 + rng.below(3) as usize {
            let (a, b, h) = (rng.range(0.2, 0.8), rng.range(0.2, 0.8), rng.range(0.15, 0.7));
            let kind = match rng.below(10) { 0 | 1 => Kind::Brick(a, h, b), 2 => Kind::Frustum(a, a, h), 3 => Kind::Frustum(a, b, h), 4 => Kind::Tube(a, a + 0.2, h), 5 => Kind::Ball(a), 6 => Kind::Torus(a + 0.3, 0.2), 7 => Kind::Ell(a + 0.2, b + 0.2, 0.2, h), 8 => Kind::Frame(a, b, 0.2, h), _ => Kind::Socket(a, a + 0.2, h) };
            let c = [rng.range(-0.7, 0.7), rng.range(-0.6, 0.6), rng.range(-0.7, 0.7)];
            let q = rng.range(0.0, 2.0 * PI);
            let th = if rng.below(2) == 0 { 0.0 } else { rng.range(0.0, 1.5) };
            let op = if joined && i > 0 && rng.below(3) == 0 { '-' } else { '+' };
            parts.push((op, Prim { kind, k: unit([q.cos(), 0.4, q.sin()]), th, c }));
        }
        let made = std::panic::catch_unwind(|| {
            let bodies: Vec<_> = parts.iter().map(|(_, p)| p.body::<T>()).collect::<Option<_>>()?;
            if !joined { return Some(beside(bodies)); }
            let mut all = done(bodies[0].clone());
            for ((op, _), b) in parts.iter().zip(&bodies).skip(1) { all = both::<T>(if *op == '+' { "+" } else { "-" }, &all, &done(b.clone()))?; }
            Some(all)
        });
        let Ok(Some(body)) = made else { say_so("not built".into()); continue };
        let m = RigidMotion::rotation(dir::<T>([rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 0.3]), T::from_f64(rng.range(0.1, 3.0))).unwrap();
        let moved = topo::transform_rigid(&raw::<T>(&body), &m).ok().and_then(|b| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| done::<T>(b))).ok());
        for _ in 0..4 {
            let q = rng.range(0.0, 2.0 * PI);
            let p = match rng.below(4) { 0 | 1 => [0.0, 1.0, 0.0], 2 => [q.cos(), 0.0, q.sin()], _ => unit([q.cos(), rng.range(-1.0, 1.0), q.sin()]) };
            let r = releases_along(&body, dir(p), band(), tol());
            let name = || format!("p {p:?} {parts:?}");
            let [u, v] = square_to(p);
            let mut two = 0;
            if !matches!(r, Release::Refuted(_)) { for i in -60..60 { for j in -60..60 { let x = plus(plus([0.0; 3], u, (i as f64 + 0.417) / 30.0), v, (j as f64 + 0.283) / 30.0); let l = runs(&parts, x, p); if l.windows(2).any(|w| w[1].0 - w[0].1 > 1e-6) { two += 1; } } } }
            match &r {
                Release::Proven => if two > 0 { wrong += 1; println!("WRONG proven {two}: {}", name()); },
                Release::Refuted(f) => {
                    let mid = |x: T| 0.5 * (x.lo() + x.hi());
                    let at = |x: Point3<T>| [mid(x.x), mid(x.y), mid(x.z)];
                    let (from, gap, reach) = (at(f.from), mid(f.gap), mid(f.reach));
                    let c = plus(from, p, gap / 2.0);
                    let line = runs(&parts, c, p);
                    let e = 1e-7_f64.max(1e-9 / reach);
                    if !line.iter().any(|x| (x.1 + gap / 2.0).abs() < e) || !line.iter().any(|x| (x.0 - gap / 2.0).abs() < e) || line.iter().any(|x| x.0 < gap / 2.0 - e && x.1 > -gap / 2.0 + e) { wrong += 1; println!("WRONG ends {line:?} {f:?} {}", name()); }
                    for k in 0..48 { for part in [0.999, 0.7, 0.35] { let t = k as f64 * PI / 24.0;
                        let q = plus(plus(c, u, reach * part * t.cos()), v, reach * part * t.sin());
                        if runs(&parts, q, p).len() < 2 { wrong += 1; println!("WRONG reach at {k} {part}: {f:?} {}", name()); break; } } }
                }
                Release::NotDecided { .. } => if two > 0 { println!("MISSED {two}: {}", name()); },
            }
            let what = match &r { Release::NotDecided { .. } => format!("{} {}", why(&r), if two > 0 { "MISSED" } else { "releases" }), r => say(r).into() };
            if let Some(moved) = &moved { let is = releases_along(moved, m.turn(dir(p)), band(), tol()); if say(&is) != say(&r) { say_so(format!("moved: {} to {}", say(&r), say(&is))); println!("MOVED {} to {}: {}", say(&r), why(&is), name()); } }
            say_so(what);
        }
    }
    println!("{seed}: wrong {wrong}: {tally:#?}");
    assert_eq!(wrong, 0);
}
#[test] fn plain_solids_f64() { plain_draws::<f64>("outline_plain_solids", draws(), false); }
#[test] fn plain_joined_f64() { plain_draws::<f64>("outline_plain_joined", draws(), true); }
#[test] fn plain_solids_interval() { plain_draws::<Interval>("outline_plain_solids", draws(), false); }
#[test] fn plain_joined_interval() { plain_draws::<Interval>("outline_plain_joined", draws(), true); }

/// How far a rounded corner's cover goes over the flat beside it, turned.
#[test]
fn a_corners_cover_turned() {
    let cube = done(brick::<f64>([(-0.5, 0.5), (-0.4, 0.4), (0.0, 0.6)]));
    let edges: Vec<_> = cube.edges().map(|(k, _)| k).collect();
    let round = sweep::blend::fillet_edges(&cube, &edges, 0.1, tol()).unwrap().body;
    for turn in [0.0, 1e-3, 0.1, 0.7] {
        let m = RigidMotion::rotation(dir([0.3, 0.2, 1.0]), turn).unwrap();
        let b = done::<f64>(topo::transform_rigid(&raw::<f64>(&round), &m).unwrap());
        for f in b.face_views().filter(|f| f.surface().unwrap().kind() == geom::SurfaceKind::Sphere).take(2) {
            let cover = b.face_cover(f.key(), band()).unwrap();
            println!("{turn}: x {:?} y {:?}, truth 0.4 to 0.5 and 0.3 to 0.4 either side", cover.range_along(Point3::new(0.0, 0.0, 0.0), m.turn(dir([1.0, 0.0, 0.0])).get()), cover.range_along(Point3::new(0.0, 0.0, 0.0), m.turn(dir([0.0, 1.0, 0.0])).get()));
        }
    }
}

/// Small errors that line up: narrow bricks side by side over a block, and
/// thin tubes one round another over a rod, each some part of ε wide.
#[test]
fn lined_up() {
    let eps = 0.004;
    for n in [1usize, 3, 6] { for (whole, round) in [(1.5, false), (1.6, false), (0.48, true), (0.52, true)] {
        let w = whole * eps / n as f64;
        let mut parts = vec![('+', Prim { kind: if round { Kind::Frustum(whole * eps, whole * eps, 0.3) } else { Kind::Brick(0.3, 0.3, 0.3) }, k: [1.0, 0.0, 0.0], th: 0.0, c: if round { [0.0; 3] } else { [0.3, 0.0, 0.0] } })];
        for i in 0..n { let y = 0.5 + 0.4 * i as f64; let at = w * i as f64;
            parts.push(('+', if round { Prim { kind: if i == 0 { Kind::Frustum(w, w, 0.2) } else { Kind::Tube(at, at + w, 0.2) }, k: [1.0, 0.0, 0.0], th: 0.0, c: [0.0, y, 0.0] } } else { Prim { kind: Kind::Brick(w / 2.0, 0.2, 0.3), k: [1.0, 0.0, 0.0], th: 0.0, c: [at + w / 2.0, y, 0.0] } })); }
        let body = beside(parts.iter().map(|(_, p)| p.body::<f64>().unwrap()).collect());
        let r = releases_along(&body, dir([0.0, 1.0, 0.0]), wide(eps), tol());
        println!("{n} that add up to {whole} of eps, round {round}: {}, truly {:.2} of eps", why(&r), overhang(&parts, [0.0, 1.0, 0.0], 0.05, eps / 20.0, 40) / 20.0);
    } }
}

/// One solid: a plate with round or rounded bosses on both sides.
#[test]
fn bosses_on_one_plate() {
    for n in [4usize, 8, 12] {
        let mut b = done(brick::<f64>([(0.0, n as f64), (0.0, n as f64), (0.0, 0.3)]));
        let t = std::time::Instant::now();
        for i in 0..n { for j in 0..n { let pin = done(drawn::<f64>(vec![disc(i as f64 + 0.5, j as f64 + 0.5, 0.3)], (-0.4, 0.7))); b = both::<f64>("+", &b, &pin).unwrap(); } }
        println!("{n}x{n} built in {:?}, {} solids", t.elapsed(), b.solids().count());
        for p in [Z, unit([0.001, 0.0005, 1.0])] { show::<f64>("round bosses on both sides", &b, p); }
    }
}

/// A box over a ball beside it, whose shadows overlap by 0.5 m, turned with
/// its pull every way: no answer is `Proven`.
#[test]
fn a_box_over_a_ball_turned() {
    let mut rng = test_utils::fuzz::start("outline_box_over_ball");
    let parts = [('+', Prim { kind: Kind::Brick(0.736457494205335, 0.49110440972654434, 0.42263376075508663), k: [1.0, 0.0, 0.0], th: 0.0, c: [-0.33223784326131545, 0.40572258530889316, -0.25373179896697995] }), ('+', Prim { kind: Kind::Ball(0.609886913911148), k: [1.0, 0.0, 0.0], th: 0.0, c: [0.44549216547242154, -0.5572115757859104, 0.2174553589392001] })];
    let body = beside(parts.iter().map(|(_, p)| p.body::<f64>().unwrap()).collect());
    let y: P = [0.0, 1.0, 0.0];
    let up = runs(&parts, [0.1, 0.0, 0.0], y);
    println!("a line at x 0.1, z 0 meets {up:?}; as drawn {}", why(&releases_along(&body, dir(y), band(), tol())));
    let mut said = BTreeMap::<String, usize>::new();
    let mut wrong = 0;
    for k in 0..draws() * 20 {
        let axis = [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)];
        let by = rng.range(0.0, 6.2);
        let m = RigidMotion::rotation(dir(axis), by).unwrap();
        let moved = done::<f64>(topo::transform_rigid(&raw::<f64>(&body), &m).unwrap());
        let q = m.turn(dir(y));
        let r = releases_along(&moved, q, band(), tol());
        *said.entry(why(&r)).or_default() += 1;
        if matches!(r, Release::Proven) { wrong += 1; if wrong < 4 {
            let at = |x: P| spin(x, unit(axis), by);
            println!("PROVEN {k}: turned by {by} about {axis:?}, pull {:?}", q.get());
            for s in [plus([0.1, 0.0, 0.0], y, up[0].0 + 0.01), plus([0.1, 0.0, 0.0], y, 0.5 * (up[0].1 + up[1].0)), plus([0.1, 0.0, 0.0], y, up[1].0 + 0.01)] { let x = at(s); println!("   {:?} is {:?}", x, topo::point_in_solid(&moved, Point3::new(x[0], x[1], x[2]), band(), tol())); }
            for f in moved.face_views() { let c = moved.face_cover(f.key(), band()); println!("   {:?} {:?} cover along the pull {:?}", f.key(), f.surface().unwrap().kind(), c.map(|c| c.range_along(at([0.44549216547242154, -0.5572115757859104, 0.2174553589392001]).into_point(), q.get()))); }
        } }
    }
    println!("{said:?}");
    assert_eq!(wrong, 0, "false proofs");
}
trait IntoPoint { fn into_point(self) -> Point3<f64>; }
impl IntoPoint for P { fn into_point(self) -> Point3<f64> { Point3::new(self[0], self[1], self[2]) } }

/// The same as one solid, the box and the ball held by arms to a post at
/// their side; and with the ball bored along the pull.
fn held_turned<T: Lane>(lane: &str, n: usize) {
    let mut rng = test_utils::fuzz::start("outline_box_over_ball_held");
    let brick = |lo: P, hi: P| Prim { kind: Kind::Brick((hi[0] - lo[0]) / 2.0, hi[1] - lo[1], (hi[2] - lo[2]) / 2.0), k: [1.0, 0.0, 0.0], th: 0.0, c: [(hi[0] + lo[0]) / 2.0, lo[1], (hi[2] + lo[2]) / 2.0] };
    let top = brick([-1.07, 0.4, -0.67], [0.4, 0.9, 0.17]);
    let ball = Prim { kind: Kind::Ball(0.61), k: [1.0, 0.0, 0.0], th: 0.0, c: [0.445, -0.55, 0.217] };
    let bore = Prim { kind: Kind::Frustum(0.1, 0.1, 3.0), k: [1.0, 0.0, 0.0], th: 0.0, c: [0.7, -2.0, 0.4] };
    let arms = [brick([1.2, -0.65, 0.1], [1.4, 0.8, 0.3]), brick([0.9, -0.65, 0.12], [1.3, -0.45, 0.28]), brick([0.3, 0.55, 0.11], [1.3, 0.75, 0.16])];
    let made = |p: &Prim| done(p.body::<T>().unwrap());
    let one = arms.iter().chain([&ball]).try_fold(made(&top), |all, p| both::<T>("+", &all, &made(p)));
    let bored = both::<T>("-", &made(&ball), &made(&bore)).map(|b| beside(vec![raw::<T>(&made(&top)), raw::<T>(&b)]));
    let plain = Some(beside(vec![raw::<T>(&made(&top)), raw::<T>(&made(&ball))]));
    for (name, body) in [("two solids", plain), ("one solid", one), ("a bored ball", bored)] {
        let Some(body) = body else { println!("{lane} {name}: not built"); continue };
        let mut said = BTreeMap::<String, usize>::new();
        for _ in 0..n {
            let axis = [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)];
            let m = RigidMotion::rotation(dir::<T>(axis), T::from_f64(rng.range(0.0, 6.2))).unwrap();
            let moved = done::<T>(topo::transform_rigid(&raw::<T>(&body), &m).unwrap());
            *said.entry(why(&releases_along(&moved, m.turn(dir([0.0, 1.0, 0.0])), band(), tol()))).or_default() += 1;
        }
        println!("{lane} {name} ({} solids): {said:?}", body.solids().count());
    }
}
#[test] fn held_turned_f64() { held_turned::<f64>("f64", draws() * 5); }
#[test] fn held_turned_interval() { held_turned::<geom_core::Interval>("interval", 300); }
/// How long the box over the bored ball takes to build, to turn and to ask.
#[test]
fn bored_ball_times() {
    let clock = std::time::Instant::now;
    let ball = Prim { kind: Kind::Ball(0.61), k: [1.0, 0.0, 0.0], th: 0.0, c: [0.445, -0.55, 0.217] };
    let bore = Prim { kind: Kind::Frustum(0.1, 0.1, 3.0), k: [1.0, 0.0, 0.0], th: 0.0, c: [0.7, -2.0, 0.4] };
    let top = Prim { kind: Kind::Brick(0.735, 0.5, 0.42), k: [1.0, 0.0, 0.0], th: 0.0, c: [-0.335, 0.4, -0.25] };
    let t = clock();
    let b = both::<f64>("-", &done(ball.body::<f64>().unwrap()), &done(bore.body::<f64>().unwrap())).unwrap();
    let body = beside(vec![top.body::<f64>().unwrap(), raw(&b)]);
    println!("built in {:?}", t.elapsed());
    for by in [0.0, 0.1, 0.7] {
        let m = RigidMotion::rotation(dir::<f64>([0.3, 0.5, 0.8]), by).unwrap();
        let t = clock();
        let moved = done::<f64>(topo::transform_rigid(&raw::<f64>(&body), &m).unwrap());
        let turned = t.elapsed();
        let t = clock();
        let r = releases_along(&moved, m.turn(dir([0.0, 1.0, 0.0])), band(), tol());
        println!("turned by {by} in {turned:?}, asked in {:?}: {}", t.elapsed(), why(&r));
    }
}

// ---- The second reading. ----

/// Inside an outline of straight sides and arcs, bulging either way: in the
/// polygon of its corners, and turned over in each arc's cap.
fn in_arcs(c: &[Corner], x: f64, y: f64) -> bool {
    let mut is = false;
    for i in 0..c.len() {
        let ((ax, ay, b), (bx, by, _)) = (c[i], c[(i + 1) % c.len()]);
        if (ay > y) != (by > y) && x < ax + (bx - ax) * (y - ay) / (by - ay) { is = !is; }
        if b == 0.0 { continue; }
        // The arc is to the right of the side where the bulge is above zero.
        let (dx, dy) = (bx - ax, by - ay);
        let off = (1.0 - b * b) / (4.0 * b);
        let (cx, cy) = (0.5 * (ax + bx) - off * dy, 0.5 * (ay + by) + off * dx);
        let right = (x - ax) * dy - (y - ay) * dx;
        if right * b > 0.0 && (x - cx).hypot(y - cy) < (ax - cx).hypot(ay - cy) { is = !is; }
    }
    is
}

/// **Two thin plates one over another along an askew pull**, the lower with a
/// hole, the upper that hole's outline changed by parts of ε, its corners
/// joined by arcs of every turn, both ways. Asked at a wide band, as drawn and
/// turned, and held to discs of lines.
fn arc_draws<T: Lane>(seed: &str, want: usize) {
    let mut rng = test_utils::fuzz::start(seed);
    let mut tally = BTreeMap::<String, usize>::new();
    let mut wrong = 0;
    let eps = 0.004;
    for _ in 0..want {
        let n = 2 + rng.below(4) as usize;
        let kinds = rng.below(3);
        let hole: Vec<Corner> = (0..n).map(|i| {
            let t = 2.0 * PI * (i as f64 + rng.range(-0.25, 0.25)) / n as f64;
            let r = rng.range(0.25, 0.5);
            let b = match rng.below(5) { 0 | 1 if n > 2 => 0.0, 2 if kinds == 1 => rng.range(1.0, 1.6), 3 if kinds == 2 => -rng.range(0.05, 0.6), _ => rng.range(0.05, 0.9) };
            (r * t.cos(), r * t.sin(), b)
        }).collect();
        let mut hole = hole;
        let convex = seed.contains("convex");
        if convex {
            // Each corner's turn shared out between its two arcs.
            let way = |i: usize| (hole[(i + 1) % n].1 - hole[i % n].1).atan2(hole[(i + 1) % n].0 - hole[i % n].0);
            let turn: Vec<f64> = (0..n).map(|i| (way(i) - way(i + n - 1)).rem_euclid(2.0 * PI)).collect();
            if turn.iter().any(|&t| t < 0.05 || t > PI + 1e-9) { continue; }
            let mut left = turn.clone();
            for i in 0..n { let room = left[i].min(left[(i + 1) % n]); let half = if n > 2 && rng.below(3) == 0 { 0.0 } else if rng.below(3) == 0 { room - 0.01 } else { room * rng.range(0.1, 0.95) };
                left[i] -= half; left[(i + 1) % n] -= half; hole[i].2 = (half.min(2.2) / 2.0).tan(); }
        }
        let size = if convex { [0.0, 0.1, 0.4, 0.8, 1.2][rng.below(5) as usize] } else { [0.0, 0.1, 0.3, 1.0, 3.0][rng.below(5) as usize] } * eps;
        let one = rng.below(3);
        let mut small = |on: bool| if on { size * rng.range(-1.0, 1.0) } else { 0.0 };
        let shift = [small(one == 1), small(one == 1)];
        let post: Vec<Corner> = hole.iter().map(|&(x, y, b)| (x + shift[0] + small(one != 1), y + shift[1] + small(one != 1), if b == 0.0 { 0.0 } else { b + small(one == 2) * 3.0 })).collect();
        let lean = if convex { [0.0, 0.0, 0.0, 0.03, 0.1][rng.below(5) as usize] } else { [0.0, 0.0, 0.3, 0.8, 1.15][rng.below(5) as usize] };
        let q = rng.range(0.0, 2.0 * PI);
        let p = unit([lean * q.cos(), lean * q.sin(), 1.0]);
        let tan = p[0].hypot(p[1]) / p[2];
        let h = if tan == 0.0 { 0.1 } else { [0.02, 0.15][rng.below(2) as usize] * eps / tan };
        let at = [p[0] / p[2], p[1] / p[2]];
        let big = vec![(-1.5, -1.5, 0.0), (1.5, -1.5, 0.0), (1.5, 1.5, 0.0), (-1.5, 1.5, 0.0)];
        let moved: Vec<Corner> = post.iter().map(|&(x, y, b)| (x + at[0], y + at[1], b)).collect();
        let made = std::panic::catch_unwind(|| beside(vec![drawn::<T>(vec![lp(&big), lp(&hole)], (0.0, h)), drawn::<T>(vec![lp(&moved)], (1.0, 1.0 + h))]));
        let Ok(body) = made else { *tally.entry("not built".into()).or_default() += 1; continue };
        // Whether the line through `x` has both.
        let two = |x: P| {
            let on = |low: f64, c: &[Corner], out: bool| (0..=8).any(|k| { let z = low + h * k as f64 / 8.0; let y = plus(x, p, (z - x[2]) / p[2]); in_arcs(c, y[0], y[1]) != out });
            on(0.0, &hole, true) && on(1.0, &moved, false)
        };
        let [u, v] = square_to(p);
        let full = |x: P, r: f64, rings: usize, round: usize| two(x) && (1..=rings).rev().all(|k| (0..round).all(|j| { let t = 2.0 * PI * j as f64 / round as f64; let r = r * k as f64 / rings as f64; two(plus(plus(x, u, r * t.cos()), v, r * t.sin())) }));
        // Beside each side and arc, in and out by parts of ε.
        let mut worst = 0.0_f64;
        for i in 0..n { let (a, b) = (hole[i], hole[(i + 1) % n]);
            for k in 0..=60 { let t = k as f64 / 60.0;
                let (dx, dy, bulge) = (b.0 - a.0, b.1 - a.1, a.2);
                let (x, y) = if bulge == 0.0 { (a.0 + dx * t, a.1 + dy * t) } else {
                    let off = (1.0 - bulge * bulge) / (4.0 * bulge);
                    let (cx, cy) = (0.5 * (a.0 + b.0) - off * dy, 0.5 * (a.1 + b.1) + off * dx);
                    let (sin, cos) = (4.0 * bulge.atan() * t).sin_cos();
                    let (rx, ry) = (a.0 - cx, a.1 - cy);
                    (cx + rx * cos - ry * sin, cy + rx * sin + ry * cos) };
                for d in 0..24 { let g = 2.0 * PI * d as f64 / 24.0; for r in [0.5, 1.05, 1.6, 3.0, 8.0] {
                    let c = [x + r * eps * g.cos(), y + r * eps * g.sin(), 0.0];
                    for size in [0.3, 0.6, 1.02, 1.3, 3.0, 8.0] { if size <= worst { continue; } if full(c, size * eps, 2, 8) && full(c, size * eps, 6, 48) { worst = size; } else { break; } }
                } } } }
        let turn = unit([rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)]);
        let by = rng.range(0.1, 6.0);
        let m = RigidMotion::rotation(dir::<T>(turn), T::from_f64(by)).unwrap();
        let spun = done::<T>(topo::transform_rigid(&raw::<T>(&body), &m).unwrap());
        let name = || format!("p {p:?} h {h} hole {hole:?} post {post:?}; turned {by} about {turn:?}");
        let mut said = Vec::new();
        for (body, pull, back) in [(&body, dir::<T>(p), 0.0), (&spun, m.turn(dir::<T>(p)), by)] { for pull in [pull, -pull] {
            let r = releases_along(body, pull, wide(eps), tol());
            if matches!(r, Release::Proven) && worst > 1.0 { wrong += 1; println!("WRONG proven, {worst} eps: {}", name()); }
            if let Release::Refuted(f) = &r {
                let mid = |x: T| 0.5 * (x.lo() + x.hi());
                let (a, b) = (f.from, f.to);
                let x = spin([0.5 * (mid(a.x) + mid(b.x)), 0.5 * (mid(a.y) + mid(b.y)), 0.5 * (mid(a.z) + mid(b.z))], turn, -back);
                if !full(x, 0.999 * mid(f.reach), 3, 48) { wrong += 1; println!("WRONG refuted: {f:?} {}", name()); }
            }
            said.push(why(&r));
        } }
        if said.iter().any(|x| x != &said[0]) { println!("APART {said:?} worst {worst}: {}", name()); *tally.entry(format!("apart {said:?}")).or_default() += 1; }
        let kind = ["within a half turn", "over a half turn", "reflex"][kinds as usize];
        let true_ = if worst == 0.0 { "releases" } else if worst < 1.02 { "within" } else { "overhangs" };
        if said[0].starts_with("OPEN") && kinds == 0 && worst == 0.0 { println!("LEFT {} size {:.2}: {}", said[0], size / eps, name()); }
        *tally.entry(format!("{kind}, lean {lean}, {true_}: {}", said[0])).or_default() += 1;
    }
    println!("{seed}: wrong {wrong}: {tally:#?}");
    assert_eq!(wrong, 0);
}
#[test] fn arc_draws_f64() { arc_draws::<f64>("outline_arcs", draws()); }
#[test] fn convex_arcs_f64() { arc_draws::<f64>("outline_convex_arcs", draws()); }
#[test] fn convex_arcs_interval() { arc_draws::<Interval>("outline_convex_arcs", draws()); }
#[test] fn arc_draws_interval() { arc_draws::<Interval>("outline_arcs", draws()); }

/// **Round parts with their poles along the pull**, with a box, a tube or a
/// frame over or under them, turned with the pull many ways, some onto
/// directions of small whole numbers.
fn poled_draws<T: Lane>(seed: &str, want: usize, turns: usize) {
    let mut rng = test_utils::fuzz::start(seed);
    let mut tally = BTreeMap::<String, usize>::new();
    let mut wrong = 0;
    for _ in 0..want {
        let (r, a) = (rng.range(0.3, 0.7), rng.range(0.05, 0.25));
        let what = rng.below(5);
        // The half section, `x` out from the axis.
        let half = (r * r - a * a).sqrt();
        let arc = |x: f64, h: f64, r: f64| ((h / r).asin() / 2.0).tan();
        let section: Option<Vec<Corner>> = match what {
            0 => None,
            1 => Some(vec![(a, -half, arc(a, half, r)), (a, half, 0.0)]),
            2 => Some(vec![(0.0, -a, 0.0), (half, -a, arc(half, a, r)), (half, a, 0.0), (0.0, a, 0.0)]),
            3 => Some(vec![(0.0, -a, 0.0), (r, -a, 0.3), (r, a, 0.0), (0.0, a, 0.0)]),
            _ => Some(vec![(a, -a, 0.0), (r, -a, 0.5), (r, a, 0.0), (a, a, 0.0)]),
        };
        let holds: Box<dyn Fn(P) -> bool> = match section.clone() { None => Box::new(move |x| dot(x, x) < r * r), Some(s) => Box::new(move |[x, y, z]| in_arcs(&s, x.hypot(z), y)) };
        let low = std::panic::catch_unwind(|| match &section { None => Some(ball_poled_y(T::from_f64(r), vec([0.0; 3]), tol())), Some(s) => turned(lp(s)) });
        let (w, d) = (rng.range(0.1, 0.6), rng.range(0.1, 0.6));
        let kind = match rng.below(4) { 0 => Kind::Tube(w, w + 0.2, 0.2), 1 => Kind::Frame(w, d, 0.2, 0.2), 2 => Kind::Frustum(w, d, 0.3), _ => Kind::Brick(w, 0.3, d) };
        let far = if rng.below(3) == 0 { 0.0 } else { 1.0 };
        let up = if rng.below(2) == 0 { 0.8 } else { -1.2 };
        let over = Prim { kind, k: [0.0, 1.0, 0.0], th: 0.0, c: [far * rng.range(-0.9, 0.9), up, far * rng.range(-0.9, 0.9)] };
        let (Ok(Some(low)), Some(top)) = (low, over.body::<T>()) else { *tally.entry("not built".into()).or_default() += 1; continue };
        let body = beside(vec![low, top]);
        let mut two = 0;
        for i in -70..70 { for j in -70..70 { let (x, z) = ((i as f64 + 0.37) / 50.0, (j as f64 + 0.71) / 50.0);
            if over.holds([x, over.c[1] + 0.1, z]) && (-70..70).any(|k| holds([x, k as f64 / 100.0 + 0.003, z])) { two += 1; } } }
        let was = releases_along(&body, dir([0.0, 1.0, 0.0]), band(), tol());
        let mut said = BTreeMap::<String, usize>::new();
        for _ in 0..turns {
            // Onto a drawn direction, or one of whole numbers.
            let to = if rng.below(2) == 0 { unit([rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)]) } else { unit([rng.below(7) as f64 - 3.0, rng.below(7) as f64 - 3.0, rng.below(7) as f64 - 2.9]) };
            let y = [0.0, 1.0, 0.0];
            let axis = cross(y, to);
            if dot(axis, axis) < 1e-6 { continue; }
            let m = RigidMotion::rotation(dir::<T>(axis), T::from_f64(dot(y, to).clamp(-1.0, 1.0).acos())).unwrap();
            let moved = done::<T>(topo::transform_rigid(&raw::<T>(&body), &m).unwrap());
            for pull in [m.turn(dir::<T>(y)), dir::<T>(to)] {
                let r = releases_along(&moved, pull, band(), tol());
                // The doubled points are of a grid 0.02 apart, so ten are a wide overlap.
                if matches!(r, Release::Proven) && two > 10 { wrong += 1; println!("WRONG proven {two}: r {r:?} {what} {section:?} {over:?} to {to:?}"); }
                if matches!(r, Release::Refuted(_)) && two == 0 { println!("CHECK refuted {what} {section:?} {over:?} to {to:?}: {r:?}"); }
                *said.entry(why(&r)).or_default() += 1;
            }
        }
        for (k, v) in said { *tally.entry(format!("{} to {k}", why(&was))).or_default() += v; }
    }
    println!("{seed}: wrong {wrong}: {tally:#?}");
    assert_eq!(wrong, 0);
}
#[test] fn poled_draws_f64() { poled_draws::<f64>("outline_poled", draws(), 40); }
#[test] fn poled_draws_interval() { poled_draws::<Interval>("outline_poled", draws(), 6); }

/// **Convex outlines of sides and arcs that are ordinary**, as a boss on both
/// sides of a plate: polygons with their corners rounded, one corner rounded,
/// a wedge of a disc, a disc with a flat.
fn rounded_polygons<T: Lane>() {
    let rounded = |c: &[(f64, f64)], r: f64, which: &dyn Fn(usize) -> bool| -> Vec<Corner> {
        let n = c.len();
        (0..n).flat_map(|i| {
            let (a, b, d) = (c[(i + n - 1) % n], c[i], c[(i + 1) % n]);
            if !which(i) { return vec![(b.0, b.1, 0.0)]; }
            let (l, m) = ((b.0 - a.0).hypot(b.1 - a.1), (d.0 - b.0).hypot(d.1 - b.1));
            let (u, v) = (((b.0 - a.0) / l, (b.1 - a.1) / l), ((d.0 - b.0) / m, (d.1 - b.1) / m));
            let turn = (u.0 * v.1 - u.1 * v.0).atan2(u.0 * v.0 + u.1 * v.1);
            let t = r * (turn / 2.0).tan();
            vec![(b.0 - u.0 * t, b.1 - u.1 * t, (turn / 4.0).tan()), (b.0 + v.0 * t, b.1 + v.1 * t, 0.0)]
        }).collect()
    };
    let gon = |n: usize| -> Vec<(f64, f64)> { (0..n).map(|i| { let t = 2.0 * PI * i as f64 / n as f64 + 0.1; (0.5 * t.cos(), 0.5 * t.sin()) }).collect() };
    let mut all: Vec<(String, Vec<Corner>)> = Vec::new();
    for n in [3, 4, 5, 6, 8] { for r in [0.03, 0.1, 0.2] { all.push((format!("{n} sides, corners of {r}"), rounded(&gon(n), r, &|_| true))); all.push((format!("{n} sides, one corner of {r}"), rounded(&gon(n), r, &|i| i == 0))); } }
    all.push(("a trapezoid, corners of 0.05".into(), rounded(&[(-0.5, -0.2), (0.5, -0.2), (0.2, 0.2), (-0.2, 0.2)], 0.05, &|_| true)));
    for turn in [90.0_f64, 150.0, 210.0, 270.0, 330.0] { let h = turn.to_radians() / 2.0; all.push((format!("a disc with a flat, {turn} degrees left"), vec![(0.5 * h.cos(), -0.5 * h.sin(), (h / 2.0).tan()), (0.5 * h.cos(), 0.5 * h.sin(), 0.0)])); }
    for turn in [60.0_f64, 90.0, 150.0] { let h = turn.to_radians() / 2.0; all.push((format!("a wedge of a disc, {turn} degrees"), vec![(0.0, 0.0, 0.0), (0.5 * h.cos(), -0.5 * h.sin(), (h / 2.0).tan()), (0.5 * h.cos(), 0.5 * h.sin(), 0.0)])); }
    for (name, outline) in all {
        let plate = done(brick::<T>([(-1.0, 1.0), (-1.0, 1.0), (0.0, 0.3)]));
        let boss = done(drawn::<T>(vec![lp(&outline)], (-0.4, 0.7)));
        let body = both::<T>("+", &plate, &boss).unwrap();
        show::<T>(&name, &body, [0.0, 0.0, 1.0]);
    }
}
#[test] fn rounded_polygons_f64() { rounded_polygons::<f64>(); }
#[test] fn rounded_polygons_interval() { rounded_polygons::<Interval>(); }
