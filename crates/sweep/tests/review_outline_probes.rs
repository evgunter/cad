//! Review probes of `topo::releases_along`'s parting of shadows. They print
//! what they find; what is asserted is what should hold.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::disallowed_methods)]

use core::f64::consts::PI;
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
enum Kind { Brick(f64, f64, f64), Frustum(f64, f64, f64), Tube(f64, f64, f64), Ball(f64), Torus(f64, f64), Ell(f64, f64, f64, f64) }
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
            Kind::Torus(a, b) => {
                let g = |t: f64| { let x = plus(o, d, t); (x[0].hypot(x[2]) - a).powi(2) + x[1] * x[1] - b * b };
                let mid = -dot(o, d); let (n, far) = (160, a + b + 0.01);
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
            Kind::Ell(a, b, t, h) => {
                // Drawn in x and z, up y: x stays, the sketch's y is −z.
                let s = drawn::<T>(vec![lp(&sharp(&[(0.0, 0.0), (0.0, -b), (t, -b), (t, -t), (a, -t), (a, 0.0)]))], (0.0, h));
                topo::transform_rigid(&s, &RigidMotion::rotation(dir([1.0, 0.0, 0.0]), T::from_f64(-PI / 2.0)).unwrap()).ok()?
            }
        };
        let b = if self.th == 0.0 { b } else { topo::transform_rigid(&b, &RigidMotion::rotation(dir(self.k), T::from_f64(self.th)).unwrap()).ok()? };
        topo::transform_rigid(&b, &RigidMotion::translation(vec(self.c)).unwrap()).ok()
    }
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
/// The farthest that a doubled line is from one that is not, on a grid of
/// step `h`: from below, to `h`. No farther than `most` is looked.
fn overhang(parts: &[(char, Prim)], p: P, far: f64, h: f64, most: f64) -> f64 {
    let [u, v] = square_to(p);
    let n = (far / h) as i32;
    let at = |i: i32, j: i32| plus(plus([0.0; 3], u, (i as f64 + 0.317) * h), v, (j as f64 + 0.713) * h);
    let w = (2 * n + 1) as usize;
    let mut two = vec![false; w * w];
    for i in -n..=n { for j in -n..=n { two[(i + n) as usize * w + (j + n) as usize] = runs(parts, at(i, j), p).len() > 1; } }
    let r = (most / h).ceil() as i32;
    let mut best = 0.0_f64;
    for i in -n..=n { for j in -n..=n {
        if !two[(i + n) as usize * w + (j + n) as usize] { continue; }
        let mut near = f64::from(r) * h;
        for a in -r..=r { for b in -r..=r {
            let (x, y) = (i + a, j + b);
            if x < -n || y < -n || x > n || y > n || !two[(x + n) as usize * w + (y + n) as usize] { near = near.min(f64::from(a * a + b * b).sqrt() * h); }
        } }
        best = best.max((near - h).max(0.0));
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
        let eps = [0.01, 0.02][rng.below(2) as usize];
        let count = 2 + rng.below(4) as usize;
        let mut parts: Vec<(char, Prim)> = Vec::new();
        let small = |rng: &mut test_utils::fuzz::Rng| match rng.below(3) { 0 => 0.0, 1 => rng.range(-1.2, 1.2), _ => rng.range(-0.3, 0.3) };
        for level in 0..count {
            let lattice = |rng: &mut test_utils::fuzz::Rng| (rng.below(5) as f64 - 2.0) * 0.3;
            let size = |rng: &mut test_utils::fuzz::Rng| [0.3, 0.3, 0.6][rng.below(3) as usize];
            let (a, b) = (size(&mut rng) + small(&mut rng) * eps, size(&mut rng) + small(&mut rng) * eps);
            let h = if joined { rng.range(0.2, 0.7) } else { rng.range(0.15, 0.4) };
            let kind = match rng.below(9) {
                0 | 1 => Kind::Brick(a, h, b), 2 | 3 => Kind::Frustum(a, a + small(&mut rng) * eps, h), 4 => Kind::Frustum(a, b, h),
                5 => Kind::Tube(a, a + 0.3, h), 6 => Kind::Ball(a), 7 => Kind::Torus(a + 0.3, 0.3), _ => Kind::Ell(a + 0.3, b + 0.3, 0.3, h) };
            let round = matches!(kind, Kind::Ball(_) | Kind::Torus(..));
            let y = level as f64 * 0.42 + rng.range(0.0, 0.1) + if round { 0.2 } else { 0.0 };
            let c = if rng.below(2) == 0 { [small(&mut rng) * eps, y, small(&mut rng) * eps] } else { [lattice(&mut rng) + small(&mut rng) * eps, y, lattice(&mut rng) + small(&mut rng) * eps] };
            let q = rng.range(0.0, 2.0 * PI);
            let (k, th) = if rng.below(3) == 0 { ([q.cos(), 0.0, q.sin()], small(&mut rng) * eps) } else { ([1.0, 0.0, 0.0], 0.0) };
            let op = if joined && level > 0 && rng.below(3) == 0 { '-' } else { '+' };
            parts.push((op, Prim { kind, k, th, c }));
        }
        let made = std::panic::catch_unwind(|| {
            let bodies: Option<Vec<_>> = parts.iter().map(|(_, p)| p.body::<T>()).collect();
            let bodies = bodies?;
            if !joined { return Some(beside(bodies)); }
            let mut all = done(bodies[0].clone());
            for ((op, _), b) in parts.iter().zip(&bodies).skip(1) { all = both(if *op == '+' { "+" } else { "-" }, &all, &done(b.clone()))?; }
            Some(all)
        });
        let Ok(Some(body)) = made else { *tally.entry("not built".into()).or_default() = (tally.get("not built").map_or(1, |x| x.0 + 1), 0.0); n += 1; continue };
        n += 1;
        for _ in 0..2 {
            let q = rng.range(0.0, 2.0 * PI);
            let by = match rng.below(4) { 0 => 0.0, 1 | 2 => small(&mut rng) * eps * 0.7, _ => rng.range(0.0, 1.5) };
            let p = unit([by * q.cos(), 1.0, by * q.sin()]);
            let r = releases_along(&body, dir(p), wide(eps), tol());
            let back = releases_along(&body, dir(p.map(|x| -x)), wide(eps), tol());
            let name = || format!("eps {eps} p {p:?} {parts:?}");
            if say(&r) != say(&back) { println!("BACK {} {} {}", why(&r), why(&back), name()); }
            let far = 2.4;
            let mut worst = 0.0;
            match &r {
                Release::Refuted(f) => {
                    let mid = |x: T| 0.5 * (x.lo() + x.hi());
                    let at = |x: Point3<T>| [mid(x.x), mid(x.y), mid(x.z)];
                    let (from, to, gap, reach) = (at(f.from), at(f.to), mid(f.gap), mid(f.reach));
                    let m = plus(from, p, gap / 2.0);
                    let mut bad = |what: String| { wrong += 1; println!("WRONG {what}: {f:?} {}", name()); };
                    let line = runs(&parts, m, p);
                    if !line.iter().any(|x| (x.1 + gap / 2.0).abs() < 1e-7) || !line.iter().any(|x| (x.0 - gap / 2.0).abs() < 1e-7) || line.iter().any(|x| x.0 < gap / 2.0 - 1e-7 && x.1 > -gap / 2.0 + 1e-7) { bad(format!("ends {line:?}")); }
                    if gap <= wide(eps).escalate() || reach <= wide(eps).escalate() || dot(plus(to, from, -1.0), p) - gap > 1e-9 { bad("size".into()); }
                    let [u, v] = square_to(p);
                    for k in 0..48 { for part in [0.999, 0.7, 0.35] { let t = k as f64 * PI / 24.0;
                        let q = plus(plus(m, u, reach * part * t.cos()), v, reach * part * t.sin());
                        if runs(&parts, q, p).len() < 2 { bad(format!("reach at {k} {part}")); break; } } }
                }
                Release::Proven => { worst = overhang(&parts, p, far, eps / 3.0, 3.0 * eps) / eps; if worst > 1.0 { wrong += 1; println!("WRONG proven, {worst} eps: {}", name()); } }
                Release::NotDecided { .. } => worst = overhang(&parts, p, far, eps * 1.5, 14.0 * eps) / eps,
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
    both("+", &done(brick([(-1.0, 1.0), (-1.0, 1.0), (0.0, 0.3)])), &done(drawn(vec![lp(boss)], (-0.5, 0.8)))).expect("the boss joins")
}
/// Convex bosses on both sides of a plate, and pockets in both.
fn convex_steps<T: Lane>() {
    let boss = [("a square boss", sharp(&[(-0.4, -0.3), (0.4, -0.3), (0.4, 0.3), (-0.4, 0.3)])), ("a rounded square boss", rounded(0.4, 0.3, 0.1)),
        ("a D boss", vec![(-0.4, -0.3, 0.0), (0.1, -0.3, 1.0), (0.1, 0.3, 0.0), (-0.4, 0.3, 0.0)]), ("a stadium boss", vec![(-0.3, -0.2, 0.0), (0.3, -0.2, 1.0), (0.3, 0.2, 0.0), (-0.3, 0.2, 1.0)]), ("a round boss", vec![(-0.3, 0.0, 1.0), (0.3, 0.0, 1.0)])];
    for (name, c) in &boss { show(name, &through::<T>(c), Z); }
    // Pockets in the top and in the bottom.
    let block = done(brick::<T>([(-1.0, 1.0), (-1.0, 1.0), (0.0, 1.0)]));
    for (name, c) in &boss {
        let top = both("-", &block, &done(drawn(vec![lp(c)], (0.7, 1.5)))).unwrap();
        let b = both("-", &top, &done(drawn(vec![lp(c)], (-0.5, 0.3)))).unwrap();
        show(&format!("pockets both sides, {name}"), &b, Z);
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
        show(&format!("discs, lens {lens}"), &two(vec![disc(0.0, 0.0, 1.0)], vec![disc(2.0 - lens, 0.0, 1.0)]), Z);
        for n in [12, 40, 60, 80, 200] { show(&format!("{n}-gons, lens {lens}"), &two(vec![lp(&ngon(n, 0.0))], vec![lp(&ngon(n, 2.0 - lens))]), Z); }
    }
    // One solid: two flanges on a frame.
    let frame = done(drawn::<f64>(vec![lp(&sharp(&[(-0.2, -1.4), (0.2, -1.4), (0.2, -0.9), (-0.2, -0.9)]))], (0.0, 1.2)));
    let low = done(drawn::<f64>(vec![disc(-0.95, -0.9, 1.0)], (0.0, 0.4)));
    let high = done(drawn::<f64>(vec![disc(0.95, -0.9, 1.0)], (0.8, 1.2)));
    let b = both("+", &frame, &low).and_then(|b| both("+", &b, &high));
    if let Some(b) = b { show("two round flanges on a post", &b, Z); }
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
        let all = both("+", &arch, &post).expect("joins");
        show(name, &all, [0.0, 1.0, 0.0]);
        for k in 0..6 {
            let m = RigidMotion::rotation(dir([0.3, 0.2, 1.0]), 0.3 + 0.4 * k as f64).unwrap();
            let moved = done(topo::transform_rigid(&raw(&all), &m).unwrap());
            let q = m.turn(dir([0.0, 1.0, 0.0]));
            println!("  {name}, turned {k}: {}", why(&releases_along(&moved, q, band(), tol())));
        }
    }
}
