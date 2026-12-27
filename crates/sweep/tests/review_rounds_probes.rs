//! Review probes of a torus about the pull. Every solid is a formula: an
//! outline turned about an axis, as a signed distance, so that a line is
//! followed by steps no longer than the surface is far.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::disallowed_methods, dead_code)]

use core::f64::consts::{PI, TAU};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use std::collections::BTreeMap;
use sweep::test_support::finished;
use topo::{Body, Release, releases_along};

type P = [f64; 3];
pub trait Lane: topo::props::CertifiedPolicy + geom_core::CertifiedBounds { const LANE: &'static str; }
impl Lane for f64 { const LANE: &'static str = "f64"; }
impl Lane for Interval { const LANE: &'static str = "interval"; }
type Done<T> = <T as topo::AtRestPolicy>::Finished;

fn tol() -> Tol { Tol::witness() }
fn eps0() -> f64 { Band::linear(tol()).unwrap().zero() }
fn wide(eps: f64) -> Band { Band::linear_at(tol(), eps).unwrap() }
fn dot(a: P, b: P) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn plus(a: P, b: P, t: f64) -> P { [a[0] + b[0] * t, a[1] + b[1] * t, a[2] + b[2] * t] }
fn cross(p: P, u: P) -> P { [p[1] * u[2] - p[2] * u[1], p[2] * u[0] - p[0] * u[2], p[0] * u[1] - p[1] * u[0]] }
fn norm(a: P) -> f64 { dot(a, a).sqrt() }
fn unit(a: P) -> P { let n = norm(a); a.map(|v| v / n) }
fn square_to(p: P) -> [P; 2] {
    let o = if p[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let u = unit(plus(o, p, -dot(o, p)));
    [u, cross(p, u)]
}
fn spin(x: P, k: P, t: f64) -> P {
    let (s, c) = t.sin_cos();
    plus(plus(x.map(|v| v * c), cross(k, x), s), k, dot(k, x) * (1.0 - c))
}
fn vec<T: Lane>(p: P) -> Vec3<T> { Vec3::new(p[0], p[1], p[2]).map(T::from_f64) }
fn dir<T: Lane>(p: P) -> UnitVec3<T> {
    match p { [x, y, z] if x == 0.0 && z == 0.0 && y == 1.0 => UnitVec3::exact_y(), _ => UnitVec3::along(vec(p)) }
}
fn mid<T: Lane>(x: T) -> f64 { 0.5 * (x.lo() + x.hi()) }
fn pt<T: Lane>(p: Point3<T>) -> P { [mid(p.x), mid(p.y), mid(p.z)] }
fn say<T: Lane>(r: &Release<T>) -> &'static str {
    match r { Release::Proven => "PROVEN", Release::Refuted(_) => "REFUTED", _ => "OPEN" }
}
fn why<T: Lane>(r: &Release<T>) -> String {
    let k = |u: &topo::Unproven| format!("{u:?}").split(|c: char| !c.is_alphabetic()).next().unwrap().to_owned();
    match r { Release::NotDecided { against, with } => format!("OPEN {}/{}", k(against), k(with)), r => say(r).to_owned() }
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9); z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb); z ^ (z >> 31) }
    fn f(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
    fn n(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    fn unit(&mut self) -> P { loop { let v = [self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0)]; let n = norm(v); if n > 0.1 && n < 1.0 { return unit(v); } } }
}
fn env(k: &str, d: usize) -> usize { std::env::var(k).ok().and_then(|x| x.parse().ok()).unwrap_or(d) }

// ---- The formula. ----
type Corner = (f64, f64, f64);
fn arc(a: Corner, b: Corner) -> (f64, f64, f64) {
    let (dx, dy, k) = (b.0 - a.0, b.1 - a.1, a.2);
    let by = (1.0 - k * k) / (4.0 * k);
    let c = (0.5 * (a.0 + b.0) - dy * by, 0.5 * (a.1 + b.1) + dx * by);
    (c.0, c.1, dx.hypot(dy) * (1.0 + k * k) / (4.0 * k.abs()))
}
fn flat_distance(o: &[Corner], x: f64, y: f64) -> f64 {
    let (mut inside, mut least) = (false, f64::INFINITY);
    for i in 0..o.len() {
        let (a, b) = (o[i], o[(i + 1) % o.len()]);
        if (a.1 > y) != (b.1 > y) && x < a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0) { inside = !inside; }
        if a.2 != 0.0 {
            let (cx, cy, r) = arc(a, b);
            let right = |x: f64, y: f64| ((b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0)) * a.2 < 0.0;
            let d = (x - cx).hypot(y - cy);
            if right(x, y) && d < r { inside = !inside; }
            let ends = (x - a.0).hypot(y - a.1).min((x - b.0).hypot(y - b.1));
            least = least.min(if d > 0.0 && right(cx + (x - cx) * r / d, cy + (y - cy) * r / d) { (d - r).abs() } else { ends });
        } else if a.0 != 0.0 || b.0 != 0.0 {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            least = least.min((x - a.0 - dx * t).hypot(y - a.1 - dy * t));
        }
    }
    if inside { -least } else { least }
}
/// An outline turned about `y`, all round or from `x` toward `−z`; or a box.
#[derive(Clone, Debug)]
enum Kind { Turned(Vec<Corner>, Option<f64>), Box(P, P) }
/// Turned by `th` about `k`, then moved by `c`.
#[derive(Clone, Debug)]
struct Prim { kind: Kind, k: P, th: f64, c: P }
impl Prim {
    fn at(kind: Kind) -> Self { Prim { kind, k: [0.0, 1.0, 0.0], th: 0.0, c: [0.0; 3] } }
    fn distance(&self, x: P) -> f64 {
        let [x, y, z] = spin(plus(x, self.c, -1.0), self.k, -self.th);
        match &self.kind {
            Kind::Turned(o, by) => {
                let d = flat_distance(o, x.hypot(z), y);
                let Some(by) = by else { return d };
                // In the wedge: past the one half plane and short of the other.
                let turn = (-z).atan2(x).rem_euclid(TAU);
                let q = x.hypot(z);
                let off = |at: f64| { let w = (turn - at).rem_euclid(TAU).min((at - turn).rem_euclid(TAU)); if w < PI / 2.0 { q * w.sin() } else { q } };
                let side = off(0.0).min(off(*by));
                if d < 0.0 && turn < *by { -(-d).min(side) } else { d.abs().min(side) }
            }
            Kind::Box(a, b) => {
                let v = [x, y, z];
                let out = (0..3).map(|i| (a[i] - v[i]).max(v[i] - b[i])).fold(f64::NEG_INFINITY, f64::max);
                out
            }
        }
    }
    fn body<T: Lane>(&self) -> Option<Body<T>> {
        let b = match &self.kind {
            Kind::Turned(o, by) => turned::<T>(o, *by)?,
            Kind::Box(a, b) => sweep::test_support::brick((a[0], b[0]), (a[1], b[1]), (a[2], b[2]), tol()),
        };
        let b = if self.th == 0.0 { b } else { topo::transform_rigid(&b, &RigidMotion::rotation(dir(self.k), T::from_f64(self.th)).unwrap()).ok()? };
        if self.c == [0.0; 3] { return Some(b); }
        topo::transform_rigid(&b, &RigidMotion::translation(vec(self.c)).unwrap()).ok()
    }
}
fn turned<T: Lane>(o: &[Corner], by: Option<f64>) -> Option<Body<T>> {
    // Two halves of one tube are a circle.
    let l = bulge_loop(o.iter().map(|&(x, y, b)| (Point2::new(x, y).map(T::from_f64), T::from_f64(b))).collect());
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![l]).validate(tol()).ok()?;
    let axis = sweep::RevolveAxis { origin: Point2::new(T::zero(), T::zero()), dir: Vec2::new(T::zero(), T::one()) };
    let by = by.map_or(sweep::Revolution::Full, |t| sweep::Revolution::Partial(T::from_f64(t)));
    Some(topo::LeafBody::into_body(sweep::revolve(&profile, axis, by, tol()).ok()?.body))
}
type Parts = Vec<(char, Prim)>;
fn done<T: Lane>(b: Body<T>) -> Option<Done<T>> { std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| finished("a part", b, tol()))).ok() }
fn build<T: Lane>(parts: &Parts) -> Option<Done<T>> {
    let mut all: Option<Done<T>> = None;
    for (op, p) in parts {
        let next = done(p.body::<T>()?)?;
        all = Some(match (all, op) {
            (None, _) => next,
            (Some(a), '&') => { let mut raw = topo::FinishedBody::into_body(a); topo::graft_disjoint(&mut raw, &next).ok()?; done(raw)? }
            (Some(a), '+') => topo::union(&a, &next, tol()).ok()?.body()?.body.clone(),
            (Some(a), _) => topo::subtract(&a, &next, tol()).ok()?.body()?.body.clone(),
        });
    }
    all
}
/// Inside, and no farther than the surface.
fn read(parts: &Parts, x: P) -> (bool, f64) {
    let (mut is, mut far) = (false, f64::INFINITY);
    for (op, p) in parts {
        let d = p.distance(x);
        far = far.min(d.abs());
        is = if *op == '-' { is && d > 0.0 } else { is || d < 0.0 };
    }
    (is, far)
}
/// The stretches of material on a line; one thinner than `small` may be missed.
fn stretches(parts: &Parts, at: P, p: P, far: f64, small: f64) -> usize {
    let (mut t, mut count, mut was) = (-far, 0, false);
    while t < far {
        let (is, d) = read(parts, plus(at, p, t));
        count += usize::from(is && !was);
        was = is;
        t += d.max(small);
    }
    count
}
/// The most that a disc of doubled lines measures, sought from drawn lines, up to `most`.
fn overhang(rng: &mut Rng, parts: &Parts, p: P, far: f64, eps: f64, most: f64, lines: usize) -> f64 {
    let [u, v] = square_to(p);
    let small = eps * 0.02;
    let two = |x: P| stretches(parts, plus(x, p, -dot(x, p)), p, 2.0 * far, small) > 1;
    let about = |x: P| -> (f64, P) {
        // The nearest line that is not doubled, of those tried.
        let mut best = (most, u);
        for i in 0..16 {
            let a = TAU * i as f64 / 16.0;
            let d = plus(u.map(|w| w * a.cos()), v, a.sin());
            for k in 1..=24 { let s = most * k as f64 / 24.0; if s >= best.0 { break; } if !two(plus(x, d, s)) { best = (s - most / 24.0, d); break; } }
        }
        best
    };
    let mut best = 0.0_f64;
    let mut tried = 0;
    let mut seeds = lines;
    while seeds > 0 && tried < 40 {
        seeds -= 1;
        // Near a drawn point of a drawn outline.
        let q = &parts[rng.n(parts.len())].1;
        let x = match &q.kind {
            Kind::Turned(o, by) => {
                let i = rng.n(o.len()); let (a, b) = (o[i], o[(i + 1) % o.len()]);
                let s = match rng.n(4) { 0 => 0.0, 1 => 1.0, _ => rng.f() };
                let (mut r, mut y) = (a.0 + (b.0 - a.0) * s, a.1 + (b.1 - a.1) * s);
                if a.2 != 0.0 { let (cx, cy, t) = arc(a, b); if rng.n(2) == 0 { r = cx + t * if rng.n(2) == 0 { 1.0 } else { -1.0 }; y = cy; } else { let w = (r - cx).hypot(y - cy).max(1e-9); let s = if a.2.abs() > 1.0 { -1.0 } else { 1.0 }; r = cx + s * (r - cx) * t / w; y = cy + s * (y - cy) * t / w; } }
                let r = r + rng.r(-3.0, 3.0) * eps * if rng.n(3) == 0 { 10.0 } else { 1.0 };
                let w = rng.r(0.0, by.unwrap_or(TAU));
                [r * w.cos(), y, -r * w.sin()]
            }
            Kind::Box(a, b) => [rng.r(a[0], b[0]), rng.r(a[1], b[1]), rng.r(a[2], b[2])],
        };
        let mut x = plus(spin(x, q.k, q.th), q.c, 1.0);
        if !two(x) { continue; }
        tried += 1;
        for _ in 0..14 {
            let (s, d) = about(x);
            best = best.max(s);
            if best >= most { return best / eps; }
            x = plus(x, d, -(most / 20.0).max(0.3 * s) * rng.r(0.5, 1.2));
            if !two(x) { break; }
        }
    }
    best / eps
}
/// What is wrong with a witness, if anything.
fn witness<T: Lane>(parts: &Parts, p: P, w: &topo::Undercut<T>, eps: f64) -> Option<String> {
    let (a, b, gap, reach) = (pt(w.from), pt(w.to), mid(w.gap), mid(w.reach));
    if !(gap > eps && reach > eps) { return Some(format!("small {gap} {reach}")); }
    let off = plus(plus(b, a, -1.0), p, -gap);
    if norm(off) > 1e-7_f64.max(eps * 0.2) { return Some(format!("askew {off:?}")); }
    for (x, name) in [(a, "from"), (b, "to")] { let d = read(parts, x).1; if d > 0.2 * eps { return Some(format!("{name} is {d} off")); } }
    let [u, v] = square_to(p);
    let m = plus(a, p, 0.5 * gap);
    for k in 0..25 {
        let s = if k == 24 { 0.0 } else { 0.98 * reach };
        let t = TAU * k as f64 / 24.0;
        let x = plus(plus(m, u, s * t.cos()), v, s * t.sin());
        if stretches(parts, x, p, 12.0, (gap * 1e-5).min(eps * 1e-3)) < 2 { return Some(format!("not doubled {s} aside at {t}")); }
    }
    None
}

// ---- Drawn parts. ----
/// A stack about `y`, with rounds; sizes near 1, some steps of a few ε.
fn stack(rng: &mut Rng, eps: f64) -> Vec<Corner> {
    let n = 2 + rng.n(3);
    let mut out = vec![(0.0, -1.0, 0.0)];
    let mut r: f64 = rng.r(0.4, 1.0);
    let mut y = -1.0;
    for i in 0..n {
        let top = -1.0 + 2.0 * (i as f64 + rng.r(0.7, 1.0)) / n as f64;
        out.push((r, y, 0.0)); out.push((r, top, 0.0));
        y = top;
        r = if rng.n(2) == 0 { r + rng.r(-1.0, 1.0) * [0.3, 1.0, 3.0][rng.n(3)] * eps } else { rng.r(0.35, 1.0) };
    }
    out.push((0.0, y, 0.0));
    // The corners rounded where there is room, with a sagitta of any kind.
    let mut o = Vec::new();
    let m = out.len();
    for i in 0..m {
        let (a, b, c) = (out[(i + m - 1) % m], out[i], out[(i + 1) % m]);
        let room = (a.0 - b.0).hypot(a.1 - b.1).min((c.0 - b.0).hypot(c.1 - b.1)) * 0.45;
        if b.0 == 0.0 || rng.n(4) == 0 || room < 3e-3 { o.push(b); continue; }
        let t = room * rng.r(0.2, 1.0);
        let w = |z: Corner| { let l = (z.0 - b.0).hypot(z.1 - b.1); ((z.0 - b.0) / l, (z.1 - b.1) / l) };
        let (p, q) = (w(a), w(c));
        let turn = -(p.0 * q.1 - p.1 * q.0);
        let k = (PI / 8.0).tan() * turn.signum();
        o.push((b.0 + p.0 * t, b.1 + p.1 * t, if rng.n(4) == 0 { k * rng.r(-0.9, 1.4) } else { k }));
        o.push((b.0 + q.0 * t, b.1 + q.1 * t, 0.0));
    }
    o
}
fn circle(major: f64, minor: f64) -> Vec<Corner> { vec![(major + minor, 0.0, 1.0), (major - minor, 0.0, 1.0)] }
/// A ring whose section is a part of a tube, closed by its chord.
fn slice(rng: &mut Rng, major: f64, minor: f64) -> Vec<Corner> {
    let (a, by) = (rng.r(0.0, TAU), rng.r(0.4, 5.5));
    let at = |v: f64| (major + minor * v.cos(), minor * v.sin());
    let (p, q) = (at(a), at(a + by));
    vec![(p.0, p.1, (by / 4.0).tan()), (q.0, q.1, 0.0)]
}
fn draw(rng: &mut Rng, kind: usize, eps: f64) -> (Parts, P) {
    let by = |rng: &mut Rng| if rng.n(4) == 0 { Some(rng.r(0.5, 6.0)) } else { None };
    let tilted = |rng: &mut Rng, mut q: Prim, most: f64| { let a = rng.r(0.0, TAU); q.k = [a.cos(), 0.0, a.sin()]; q.th = most * rng.f(); q };
    let mut parts: Parts = Vec::new();
    match kind {
        // One turned part.
        0 => { let o = stack(rng, eps); let b = by(rng); parts.push(('&', Prim::at(Kind::Turned(o, b)))); }
        // Rings one over another, overlapping by some ε or tilted by some.
        1 => {
            let (mut major, mut minor) = (rng.r(0.7, 1.5), rng.r(0.05, 0.4));
            let mut y = 0.0;
            for i in 0..2 + rng.n(2) {
                let o = if rng.n(2) == 0 { circle(major, minor) } else { slice(rng, major, minor) };
                let mut q = Prim::at(Kind::Turned(o, by(rng)));
                if i > 0 { let t = [2.0 * eps, 0.05, 0.29][rng.n(3)]; if rng.n(2) == 0 { q = tilted(rng, q, t); } if rng.n(2) == 0 { q.c = [rng.r(-2.0, 2.0) * eps, 0.0, rng.r(-2.0, 2.0) * eps]; } }
                if rng.n(3) == 0 { q.k = [1.0, 0.0, 0.0]; q.th = PI; }
                q.c[1] = y;
                parts.push(('&', q));
                let next = rng.r(0.05, 0.4);
                y += minor + next + rng.r(0.02, 0.2) + 0.3 * major;
                let over = rng.r(-1.0, 3.0) * eps;
                major = if rng.n(2) == 0 { major + minor + next - over } else { (major - minor - next + over).max(next * 1.05) };
                minor = next;
            }
        }
        // A disc or a stack with a ring over or under it.
        2 => {
            let o = stack(rng, eps);
            let wide = o.iter().map(|a| a.0).fold(0.0, f64::max);
            parts.push(('&', Prim::at(Kind::Turned(o, None))));
            let minor = rng.r(0.05, 0.3);
            let major = (wide + minor - rng.r(-1.0, 3.0) * eps).max(1.2 * minor);
            let o = if rng.n(2) == 0 { circle(major, minor) } else { slice(rng, major, minor) };
            let mut q = Prim::at(Kind::Turned(o, by(rng)));
            if rng.n(2) == 0 { q = tilted(rng, q, 1.0 * eps); }
            q.c = [rng.r(-1.0, 1.0) * eps, 1.4 * if rng.n(2) == 0 { 1.0 } else { -1.0 }, 0.0];
            parts.push(('&', q));
        }
        // A plate with seats cut in it, or a bead let in, both sides.
        3 => {
            parts.push(('+', Prim::at(Kind::Box([-2.0, -0.5, -2.0], [2.0, 0.5, 2.0]))));
            for side in [1.0, -1.0] {
                if rng.n(4) == 0 { continue; }
                let minor = rng.r(0.1, 0.35);
                let mut q = Prim::at(Kind::Turned(circle(rng.r(0.6, 1.4), minor), None));
                if rng.n(3) == 0 { q = tilted(rng, q, 1.5 * eps); }
                q.c = [0.0, side * (0.5 + rng.r(-1.0, 0.3) * minor * rng.f()), 0.0];
                parts.push((if rng.n(2) == 0 { '-' } else { '+' }, q));
            }
        }
        // Nested stacks: one bored by another, turned over.
        _ => {
            let o = stack(rng, eps);
            parts.push(('+', Prim::at(Kind::Turned(o, None))));
            let mut o = stack(rng, eps); let k = rng.r(0.3, 0.8);
            for a in &mut o { a.0 *= k; a.1 *= 0.7; }
            let mut q = Prim::at(Kind::Turned(o, None));
            q.c = [0.0, rng.r(-1.6, 1.6), 0.0];
            if rng.n(2) == 0 { q = Prim { c: q.c, ..tilted(rng, q, 1.5 * eps) }; }
            parts.push((if rng.n(2) == 0 { '-' } else { '+' }, q));
        }
    }
    let tilt = match rng.n(10) { 0..=5 => 0.0, 6 => 0.3 * eps * rng.f(), 7 => 3.0 * eps * rng.f(), 8 => 0.29 * rng.f(), _ => rng.f() };
    let a = rng.r(0.0, TAU);
    let p = if tilt == 0.0 { [0.0, 1.0, 0.0] } else { unit([tilt * a.cos(), 1.0, tilt * a.sin()]) };
    (parts, p)
}
fn draws<T: Lane>(name: &str, kinds: std::ops::Range<usize>) {
    std::panic::set_hook(Box::new(|_| {}));
    let (seed, want) = (env("SEED", 1) as u64, env("DRAWS", 100));
    let mut tally = BTreeMap::<String, usize>::new();
    let start = env("FROM", 0);
    let mut wrong = 0;
    for n in start..start + want {
        for kind in kinds.clone() {
            let mut rng = Rng(seed.wrapping_mul(0x1234_5678_9abc_def1) ^ (n as u64 * 16 + kind as u64) << 8);
            // ε of 1e-3 to 0.03, so that lines see it, or the run's own.
            let eps = if env("OWN", 0) == 1 { eps0() } else { 10f64.powf(rng.r(-3.0, -1.5)) };
            let (parts, p) = draw(&mut rng, kind, eps);
            let t0 = std::time::Instant::now();
            let Some(body) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| build::<T>(&parts))).ok().flatten() else { *tally.entry(format!("{kind} unbuilt")).or_default() += 1; continue };
            let built = t0.elapsed().as_secs_f64();
            let both = [1.0, -1.0].map(|s| releases_along(&body, dir::<T>(p.map(|v| v * s)), wide(eps), tol()));
            let took = t0.elapsed().as_secs_f64() - built;
            if took > 2.0 { println!("SLOW {name} {n} {kind}: built in {built:.2}, asked in {took:.2}, {} faces", body.face_views().count()); }
            if env("BASE", 0) == 1 {
                let t0 = std::time::Instant::now();
                let old = [1.0, -1.0].map(|s| topo::base_along(&body, dir::<T>(p.map(|v| v * s)), wide(eps), tol()));
                let old_took = t0.elapsed().as_secs_f64(); if took > 1.0 { println!("BASE took {old_took:.2} for {took:.2}"); }
                for (a, b) in both.iter().zip(&old) {
                    let b = match b { topo::BaseRelease::Proven => "PROVEN", topo::BaseRelease::Refuted(_) => "REFUTED", _ => "OPEN" };
                    if b != say(a) { *tally.entry(format!("{kind} was {b} and is {}", say(a))).or_default() += 1; if b != "OPEN" { println!("LOST {name} {seed} {n} {kind}: {b} and now {}", why(a)); } }
                }
            }
            println!("ROW {name} {seed} {n} {kind} {} | {}", say(&both[0]), why(&both[0]));
            *tally.entry(format!("{kind} {}", say(&both[0]))).or_default() += 1;
            if say(&both[0]) != say(&both[1]) { println!("BACK {name} {n} {kind}: {} / {}", why(&both[0]), why(&both[1])); }
            if env("ORACLE", 1) == 0 { continue; }
            for (s, r) in [1.0, -1.0].into_iter().zip(&both) {
                if let Release::Refuted(w) = r { if let Some(e) = witness(&parts, p.map(|v| v * s), w, eps) { wrong += 1; println!("WRONG refuted {name} {seed} {n} {kind} ε {eps}: {e}; {w:?}\n  {parts:?} {p:?}"); } }
            }
            if both.iter().any(|r| matches!(r, Release::Proven)) {
                let o = overhang(&mut rng, &parts, p, 4.0, eps, 1.3 * eps, env("LINES", 500));
                if o > 1.06 { wrong += 1; println!("WRONG proven {name} {seed} {n} {kind} ε {eps}: {o}\n  {parts:?} {p:?}"); }
                else if o > 0.0 { *tally.entry(format!("{kind} PROVEN with an overhang of {:.1}ε", (o * 5.0).floor() / 5.0)).or_default() += 1; }
            }
        }
    }
    println!("TALLY {name}: {tally:#?}; {wrong} wrong");
    assert_eq!(wrong, 0);
}
#[test] fn draws_f64() { draws::<f64>("f64", env("KIND", 0)..env("KINDS", 5)); }
#[test] fn draws_interval() { draws::<Interval>("interval", env("KIND", 0)..env("KINDS", 5)); }

// ---- The inner readings. ----
/// Radii of the leaning part of a tube, against dense points of it.
fn radii<T: Lane>() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut rng = Rng(env("SEED", 1) as u64);
    let (mut worst_near, mut worst_far, mut slack, mut read) = (f64::INFINITY, f64::INFINITY, 0.0_f64, 0);
    let mut unread = 0;
    for n in 0..env("DRAWS", 400) {
        let minor = 10f64.powf(rng.r(-2.0, 0.0));
        let major = minor * (1.0 + 10f64.powf(rng.r(-1.5, 1.5)));
        let (a, span) = (rng.r(-7.0, 7.0), match rng.n(4) { 0 => rng.r(0.01, 0.1), 1 => rng.r(5.0, 6.2), _ => rng.r(0.1, 6.2) });
        let at = |v: f64| (major + minor * v.cos(), minor * v.sin());
        let (p, q) = (at(a), at(a + span));
        let mut o = vec![(p.0, p.1, (span / 4.0).tan()), (q.0, q.1, 0.0)];
        if rng.n(8) == 0 { o = circle(major, minor); }
        let whole = o[1].2 != 0.0;
        let hollow = rng.n(3) == 0;
        let by = (!hollow && rng.n(3) == 0).then(|| rng.r(0.2, 6.0));
        let th = if rng.n(2) == 0 { PI } else { 0.0 };
        let prim = Prim { kind: Kind::Turned(o.clone(), by), k: [1.0, 0.0, 0.0], th, c: [0.0; 3] };
        let side = 2.0 * (major + minor);
        let parts = if hollow { vec![('+', Prim::at(Kind::Box([-side; 3], [side; 3]))), ('-', prim)] } else { vec![('&', prim)] };
        let Some(body) = build::<T>(&parts) else { unread += 1; continue };
        let lim = 0.3f64.min(((major - minor) / 7.0 / minor).sqrt());
        let t = match rng.n(4) { 0 => 0.0, 1 => 1e-9, 2 => lim * 0.99, _ => lim * rng.f() };
        let w = rng.r(0.0, TAU);
        let p = unit([t * w.cos(), if rng.n(2) == 0 { 1.0 } else { -1.0 }, t * w.sin()]);
        let m = match rng.n(3) { 0 => [0.0; 3], 1 => [0.0, rng.r(-2.0, 2.0) * major, 0.0], _ => [rng.r(-1.0, 1.0) * major, rng.r(-1.0, 1.0) * major, rng.r(-1.0, 1.0) * major] };
        let raw = topo::FinishedBody::into_body(body);
        let got = topo::rounds_probe::radii(&raw, dir::<T>(p), Point3::origin() + vec::<T>(m), wide(1e-9f64.max(eps0())), tol());
        if got.is_empty() { unread += 1; continue; }
        for way in 0..2 {
            let some: Vec<_> = got.iter().filter_map(|g| g.1[way]).collect();
            let near = some.iter().map(|g| g.0.lo()).fold(f64::INFINITY, f64::min);
            let far = some.iter().map(|g| g.1.hi()).fold(0.0, f64::max);
            let (mut lo, mut hi) = (f64::INFINITY, 0.0_f64);
            for i in 0..=240 { for j in 0..96 {
                let v = if whole { TAU * i as f64 / 240.0 } else { a + span * i as f64 / 240.0 };
                let u = by.unwrap_or(TAU) * j as f64 / 95.0;
                let (r, y) = at(v);
                let x = spin([r * u.cos(), y, -r * u.sin()], [1.0, 0.0, 0.0], th);
                let nn = spin([v.cos() * u.cos(), v.sin(), -v.cos() * u.sin()], [1.0, 0.0, 0.0], th);
                let lean = dot(nn, p) * if (way == 0) != hollow { 1.0 } else { -1.0 };
                if lean < 1e-9 { continue; }
                let d = plus(x, m, -1.0); let d = norm(plus(d, p, -dot(d, p)));
                lo = lo.min(d); hi = hi.max(d);
            } }
            if hi == 0.0 { continue; }
            read += 1;
            worst_near = worst_near.min((lo - near) / major); worst_far = worst_far.min((far - hi) / major);
            slack = slack.max(((lo - near).max(far - hi)) / major * f64::from(u8::from(m[0] == 0.0 && t < 1e-8)));
            if lo - near < -1e-12 * major || far - hi < -1e-12 * major { println!("WRONG radii {n} way {way}: {near} {far} of {lo} {hi}; R {major} r {minor} from {a} by {span} {by:?} hollow {hollow} th {th} p {p:?} m {m:?}"); }
        }
    }
    println!("RADII {}: near by {worst_near:e}, far by {worst_far:e}, slack on the axis {slack:e}, {read} read, {unread} not", T::LANE);
}

/// `roots_about` against the sign changes of the formula, at every scale.
fn roots_drawn<T: Lane>() {
    let mut rng = Rng(env("SEED", 1) as u64);
    let mut tally = BTreeMap::<String, usize>::new();
    let mut worst = BTreeMap::<String, f64>::new();
    for _ in 0..env("DRAWS", 20000) {
        let scale = 10f64.powf(rng.r(-3.0, 3.0));
        let major = scale * (1.0 + 10f64.powf(rng.r(-2.0, 1.5)));
        let minor = scale;
        let lim = 0.3f64.min(((major - minor) / 7.0 / minor).sqrt());
        let kind = rng.n(5);
        let t = match kind { 0 => 0.0, 1 => 10f64.powf(rng.r(-13.0, -3.0)), 2 => lim * 0.9999, _ => lim * rng.f() };
        let axis = rng.unit();
        let [u, _] = square_to(axis);
        let [a, b] = square_to(axis);
        let g = rng.r(0.0, TAU);
        let side = plus(a.map(|v| v * g.cos()), b, g.sin());
        let p = unit(plus(axis.map(|v| if rng.n(1) == 0 { v } else { v }), side, t));
        let p = if rng.n(2) == 0 { p } else { p.map(|v| -v) };
        let c = [rng.r(-1.0, 1.0) * scale, rng.r(-1.0, 1.0) * scale, rng.r(-1.0, 1.0) * scale];
        // A line at the middle plane: near tangent, on the axis, in the hole, in the tube.
        let place = rng.n(5);
        let q = match place { 0 => major + minor * (1.0 - 10f64.powf(rng.r(-14.0, -1.0))) * if rng.n(2) == 0 { 1.0 } else { -1.0 }, 1 => major * 10f64.powf(rng.r(-12.0, -1.0)), 2 => (major - minor) * rng.f(), 3 => major + minor * (1.0 + 10f64.powf(rng.r(-14.0, -1.0))), _ => major + minor * rng.r(-1.0, 1.0) };
        let w = rng.r(0.0, TAU);
        let o = plus(plus(c, a, q * w.cos()), b, q * w.sin());
        let x = plus(o, p, rng.r(-3.0, 3.0) * scale);
        let band = wide(eps0());
        let frame = geom::Frame::new(Point3::origin() + vec::<T>(c), vec::<T>(axis), vec::<T>(u));
        let radii = (T::from_f64(major), T::from_f64(minor));
        let xx = Point3::origin() + vec::<T>(x);
        let pull = UnitVec3::along(vec::<T>(p));
        let mut show = |which: &str, met: Option<Vec<T>>| {
            let f = |s: f64| { let d = plus(plus(x, p, s), c, -1.0); let z = dot(d, axis); (norm(plus(d, axis, -z)) - major).hypot(z) - minor };
            // The truth: the changes of sign, by steps no longer than it is far.
            let mut truth = Vec::new();
            let (mut s, end) = (-(6.0 * scale + 3.0 * major), 6.0 * scale + 3.0 * major);
            let mut was = f(s);
            while s < end { let next = s + was.abs().max(1e-7 * scale); let is = f(next); if (is < 0.0) != (was < 0.0) { let (mut l, mut h) = (s, next); for _ in 0..60 { let m = 0.5 * (l + h); if (f(m) < 0.0) == (was < 0.0) { l = m } else { h = m } } truth.push(0.5 * (l + h)); } s = next; was = is; }
            let key = match met {
                None => "none".to_owned(),
                Some(met) => {
                    let mut met: Vec<f64> = met.into_iter().map(mid).collect(); met.sort_by(f64::total_cmp);
                    if met.len() != truth.len() { let deep = truth.windows(2).map(|w| w[1] - w[0]).fold(0.0, f64::max) / scale; if deep > 1e-6 || met.len() > truth.len() { println!("COUNT {which} {}: {met:?} of {truth:?} place {place} t {t} R {major} r {minor}", T::LANE); } "count".to_owned() }
                    else { let e = met.iter().zip(&truth).map(|(a, b)| f(*a).abs().max(0.0 * b)).fold(0.0, f64::max) / band.zero(); let g = met.iter().zip(&truth).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max) / band.zero(); if e > 0.02 { let w = worst.entry(which.to_owned()).or_insert(0.0_f64); *w = w.max(e); "FAR off the surface".to_owned() } else if g > 0.5 { "root moved > ε/2".to_owned() } else { "good".to_owned() } }
                }
            };
            *tally.entry(format!("{which} place {place}: {key}")).or_default() += 1;
        };
        show("about", topo::rounds_probe::roots_near(&frame, radii, xx, pull, band));
        show("all", topo::rounds_probe::roots_all(&frame, radii, xx, pull, band));
    }
    println!("ROOTS {} {tally:#?} worst off the surface, in ε {worst:?}", T::LANE);
}
#[test] fn roots_f64() { roots_drawn::<f64>(); }
#[test] fn roots_interval() { roots_drawn::<Interval>(); }
#[test] fn radii_f64() { radii::<f64>(); }
#[test] fn radii_interval() { radii::<Interval>(); }

// ---- Arcs of a huge radius. ----
/// Drawn out along `z` between two heights.
fn prism<T: Lane>(loops: Vec<Vec<Corner>>, z: (f64, f64)) -> Option<Body<T>> {
    let loops = loops.into_iter().map(|o| bulge_loop(o.iter().map(|&(x, y, b)| (Point2::new(x, y).map(T::from_f64), T::from_f64(b))).collect())).collect();
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| sweep::test_support::extruded(sweep::test_support::sketch_at(T::from_f64(z.0)), loops, T::from_f64(z.1 - z.0), tol()))).ok()
}
/// How far right the right side is of the straight one, less than its bow.
fn huge<T: Lane>() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut rng = Rng(env("SEED", 1) as u64);
    let e = eps0();
    let mut tally = BTreeMap::<String, usize>::new();
    let mut shown = [0; 3];
    for n in 0..env("DRAWS", 2000) {
        let radius = 10f64.powf(rng.r(3.0, 14.0));
        let k = 1.0 / (4.0 * radius);
        let bow = 1.0 / (8.0 * radius);
        let over = e * [2.5, 3.0, 8.0, 100.0][rng.n(4)] + bow;
        let (x, y) = if rng.n(2) == 0 { (0.5, 0.0) } else { (rng.r(-3.0, 3.0), rng.r(-3.0, 3.0)) };
        let kind = n % 3;
        let sq = |l: f64, r: f64, half: f64, kl: f64, kr: f64| vec![(x + l, y - half, 0.0), (x + r, y - half, kr), (x + r, y + half, 0.0), (x + l, y + half, kl)];
        let parts: Option<(Body<T>, Body<T>)> = (|| Some(match kind {
            // A post over a hole whose right side it is over.
            0 => (prism(vec![vec![(x - 4.0, y - 4.0, 0.0), (x + 4.0, y - 4.0, 0.0), (x + 4.0, y + 4.0, 0.0), (x - 4.0, y + 4.0, 0.0)], sq(-1.2, -over, 0.5, 0.0, k)], (0.0, 0.2))?,
                  prism(vec![sq(-1.0, 0.0, 0.4, 0.0, k * 0.8)], (1.0, 1.2))?),
            // Two posts side by side, the one's bowed side over the other's hollow one.
            1 => (prism(vec![sq(-1.0, 0.0, 0.5, 0.0, k)], (0.0, 0.2))?,
                  prism(vec![sq(-over, 1.0, 0.5, -k, 0.0)], (1.0, 1.2))?),
            _ => (prism(vec![sq(-1.0, 0.0, 0.5, 0.0, k)], (0.0, 0.2))?,
                  prism(vec![sq(-over, 1.0, 0.5, 0.0, 0.0)], (1.0, 1.2))?),
        }))();
        let far = format!("1e{:02}", radius.log10().floor());
        let body = parts.and_then(|(a, b)| { let mut a = topo::FinishedBody::into_body(done::<T>(a)?); let b = done::<T>(b)?; topo::graft_disjoint(&mut a, &b).ok()?; done::<T>(a) });
        let Some(body) = body else { *tally.entry(format!("{kind} {far} unbuilt")).or_default() += 1; continue };
        let r = releases_along(&body, UnitVec3::exact_z(), wide(e), tol());
        *tally.entry(format!("{kind} {far} {}", why(&r))).or_default() += 1;
        if let Release::Proven = r { if shown[kind] < 4 { shown[kind] += 1; println!("WRONG proven huge {} kind {kind}: radius {radius:e}, {} ε over, at {x} {y}", T::LANE, (over - bow) / e); } }
    }
    println!("HUGE {} {tally:#?}", T::LANE);
}
#[test] fn huge_f64() { huge::<f64>(); }
#[test] fn huge_interval() { huge::<Interval>(); }

/// Two slabs turned a little about an axis far off, the one's round edge over the other.
#[test] fn far_tori() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut rng = Rng(env("SEED", 1) as u64);
    let e = eps0();
    let mut tally = BTreeMap::<String, usize>::new();
    for _ in 0..env("DRAWS", 1000) {
        let far = 10f64.powf(rng.r(3.0, 11.0));
        let over = e * [2.5, 4.0, 10.0][rng.n(3)];
        let q = (PI / 8.0).tan();
        // Sections in x and y, each side rounded, with x from the far axis.
        let one = |l: f64, r: f64, y: f64| vec![(l + 0.1, y, 0.0), (r - 0.1, y, q), (r, y + 0.1, 0.0), (r, y + 0.2, q), (r - 0.1, y + 0.3, 0.0), (l + 0.1, y + 0.3, q), (l, y + 0.2, 0.0), (l, y + 0.1, q)];
        let make = |o: Vec<Corner>| -> Option<Done<f64>> {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let l = bulge_loop(o.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect());
                let profile = Profile::new(SketchPlane::<f64>::xy(), vec![l]).validate(tol()).ok()?;
                let axis = sweep::RevolveAxis { origin: Point2::new(-far, 0.0), dir: Vec2::new(0.0, 1.0) };
                done(topo::LeafBody::into_body(sweep::revolve(&profile, axis, sweep::Revolution::Partial(1.0 / far), tol()).ok()?.body))
            })).ok().flatten()
        };
        let body = (|| { let mut a = topo::FinishedBody::into_body(make(one(-1.0, 0.0, 0.0))?); let b = make(one(-over, 1.0, 1.0))?; topo::graft_disjoint(&mut a, &b).ok()?; done::<f64>(a) })();
        let d = format!("1e{:02}", far.log10().floor());
        let Some(body) = body else { *tally.entry(format!("{d} unbuilt")).or_default() += 1; continue };
        let r = releases_along(&body, UnitVec3::exact_y(), wide(e), tol());
        *tally.entry(format!("{d} {}", why(&r))).or_default() += 1;
        if let Release::Proven = r { println!("WRONG proven far torus: axis {far:e} off, {} ε over", over / e); }
    }
    println!("FAR {tally:#?}");
}

/// A disc whose rim's tube goes a little past its widest, under a ring over that
/// rim: its axis the way of the pull or against it.
#[test] fn which_half_leans() {
    for turned_over in [false, true] {
        for v in [0.5, 1.0] {
            for flip in [1.0, -1.0] {
                // The tube from v below its widest to its top, about 1 from the axis.
                let at = |a: f64| (1.0 + 0.5 * a.cos(), 0.5 * a.sin());
                let (lo, hi) = if flip > 0.0 { (-v, PI / 2.0) } else { (-PI / 2.0, v) };
                let (a, b) = (at(lo), at(hi));
                let disc = vec![(0.0, a.1, 0.0), (a.0, a.1, ((hi - lo) / 4.0).tan()), (b.0, b.1, 0.0), (0.0, b.1, 0.0)];
                // Over what of the disc's shadow is nearer than the tube's edge below.
                let (r0, r1) = (1.05, 1.0 + 0.5 * v.cos() - 0.02);
                let ring = vec![(r0, 1.0 * flip, 0.0), (r1, 1.0 * flip, 0.0), (r1, 1.2 * flip, 0.0), (r0, 1.2 * flip, 0.0)];
                let ring = if flip > 0.0 { ring } else { ring.into_iter().rev().collect() };
                let th = if turned_over { PI } else { 0.0 };
                let parts: Parts = [disc, ring].map(|o| ('&', Prim { kind: Kind::Turned(o, None), k: [1.0, 0.0, 0.0], th, c: [0.0; 3] })).to_vec();
                let body = build::<f64>(&parts).expect("it builds");
                let r = [1.0, -1.0].map(|s| releases_along(&body, dir([0.0, s, 0.0]), wide(eps0()), tol()));
                println!("HALF over {turned_over} v {v} flip {flip}: {} {}", why(&r[0]), why(&r[1]));
            }
        }
    }
}

/// A plate of round holes with a round pin in each, against main's answer.
#[test] fn pins_in_holes() {
    for side in [8usize, 14, 20] {
        let hole = |r: f64| -> Vec<Vec<Corner>> { (0..side * side).map(|k| { let (x, y) = ((k % side) as f64, (k / side) as f64); vec![(x + r, y, 1.0), (x - r, y, 1.0)] }).collect() };
        let s = side as f64;
        let mut loops = vec![vec![(-1.0, -1.0, 0.0), (s, -1.0, 0.0), (s, s, 0.0), (-1.0, s, 0.0)]];
        loops.extend(hole(0.3));
        let mut all = prism::<f64>(loops, (0.0, 0.2)).unwrap();
        for pin in hole(0.25) { let pin = done::<f64>(prism(vec![pin], (-0.2, 0.5)).unwrap()).unwrap(); topo::graft_disjoint(&mut all, &pin).unwrap(); }
        let body = done::<f64>(all).unwrap();
        for tilt in [0.0, 0.01] {
            let pull = if tilt == 0.0 { UnitVec3::exact_z() } else { dir([tilt, 0.0, 1.0]) };
            for _ in 0..2 {
                let t = std::time::Instant::now(); let a = releases_along(&body, pull, wide(eps0()), tol()); let new = t.elapsed().as_secs_f64();
                let t = std::time::Instant::now(); let _b = topo::base_along(&body, pull, wide(eps0()), tol()); let old = t.elapsed().as_secs_f64();
                println!("PINS {side}: tilt {tilt}: {} {new:.2} s, main {old:.2} s", say(&a));
            }
        }
    }
}

/// The hollow side of a tube: a disc with a round groove about its rim, more of it
/// below the neck than above, and a ring over what the lower part alone is under.
#[test] fn which_half_leans_on_a_hollow() {
    for turned_over in [false, true] {
        for flip in [1.0, -1.0] {
            let v: f64 = 0.7;
            let at = |a: f64| (1.5 + 0.5 * a.cos(), 0.5 * a.sin() * flip);
            let (a, b) = (at(1.5 * PI), at(PI - v));
            let k = -((PI / 2.0 + v) / 4.0).tan() * flip;
            let o = vec![(0.0, -0.8 * flip, 0.0), (1.8, -0.8 * flip, 0.0), (1.8, a.1, 0.0), (a.0, a.1, k), (b.0, b.1, 0.0), (0.0, b.1, 0.0)];
            let ring = vec![(1.2, 0.8 * flip, 0.0), (1.4, 0.8 * flip, 0.0), (1.4, 1.0 * flip, 0.0), (1.2, 1.0 * flip, 0.0)];
            let over = |o: Vec<Corner>| -> Vec<Corner> { if flip > 0.0 { o } else { let n = o.len(); (0..n).rev().map(|i| (o[i].0, o[i].1, -o[(i + n - 1) % n].2)).collect() } };
            let th = if turned_over { PI } else { 0.0 };
            let parts: Parts = [over(o), over(ring)].map(|o| ('&', Prim { kind: Kind::Turned(o, None), k: [1.0, 0.0, 0.0], th, c: [0.0; 3] })).to_vec();
            let Some(body) = build::<f64>(&parts) else { println!("HOLLOW unbuilt"); continue };
            let r = [1.0, -1.0].map(|s| releases_along(&body, dir([0.0, s, 0.0]), wide(eps0()), tol()));
            println!("HOLLOW over {turned_over} flip {flip}: {} {}", why(&r[0]), why(&r[1]));
        }
    }
}
/// A thin ring seen askew is nearer its middle by the cosine: a disc square to the
/// pull, over the ends of it that come near.
#[test] fn a_ring_askew_is_nearer() {
    let t: f64 = 0.28;
    let p = unit([t, 1.0, 0.0]);
    let th = -t.atan();
    let c = p.map(|v| v * 1.5);
    let disc = vec![(0.0, 0.0, 0.0), (2.85, 0.0, 0.0), (2.85, 0.1, 0.0), (0.0, 0.1, 0.0)];
    let parts: Parts = vec![('&', Prim::at(Kind::Turned(circle(3.0, 0.1), None))), ('&', Prim { kind: Kind::Turned(disc, None), k: [0.0, 0.0, 1.0], th, c })];
    let body = build::<f64>(&parts).unwrap();
    let mut rng = Rng(3);
    println!("ASKEW {:?}; doubled by {} at least", [1.0, -1.0].map(|s| why(&releases_along(&body, dir(p.map(|v| v * s)), wide(eps0()), tol()))), overhang(&mut rng, &parts, p, 4.0, 0.01, 0.03, 500));
}

/// The unit tests of release.rs on a torus, word for word but for the doors.
mod unit_rows {
    use super::*;
    use topo::rounds_probe::{once as entered_once, roots_near as roots_about, spans};
    fn leant(tan: f64, turn: f64) -> UnitVec3<f64> {
        UnitVec3::along(Vec3::new(tan * turn.cos(), tan * turn.sin(), 1.0))
    }    #[test]
    fn a_line_near_a_toruss_axis_enters_it_once() {
        let entries = |major: f64, minor: f64, t: f64, (x, y): (f64, f64)| {
            let inside = |z: f64| {
                let q = (x + z * t).hypot(y);
                (q - major).powi(2) + z * z < minor * minor
            };
            let at = |k: i32| inside(minor * 1.01 * f64::from(k) / 400.0);
            (-400..400).filter(|&k| !at(k) && at(k + 1)).count()
        };
        let axis = Vec3::new(0.0, 0.0, 1.0);
        for major in [1.02_f64, 1.2, 2.0, 5.0] {
            // The farthest that is let through, and well past any that is.
            let t = 0.3_f64.min(((major - 1.0) / 7.0).sqrt());
            let once =
                |t: f64| entered_once((major, 1.0), axis, UnitVec3::along(Vec3::new(t, 0.0, 1.0)));
            assert!(once(t * 0.999) && !once(t * 1.001), "{major}");
            let most = |t: f64| {
                let ring = [major - 1.0, major + 1.0].into_iter().flat_map(|edge| {
                    (-20..=20).map(move |k| edge + f64::from(k) * 0.01 * t.min(1.0))
                });
                let across = (0..40).map(|k| f64::from(k) * (major + 1.0) / 40.0);
                ring.chain(across)
                    .flat_map(|q| {
                        (0..16).map(move |k| {
                            let turn = core::f64::consts::TAU * f64::from(k) / 16.0;
                            (q * turn.cos(), q * turn.sin())
                        })
                    })
                    .map(|at| entries(major, 1.0, t, at))
                    .max()
            };
            assert_eq!(most(t * 0.999), Some(1), "{major}");
            assert_eq!(most(6.0 * major), Some(2), "{major}");
        }
    }    #[test]
    fn a_line_near_a_toruss_axis_meets_it_where_the_tube_is() {
        let origin = Point3::new(0.2, -0.1, 0.3);
        let [x, z] = [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0)];
        let frame = geom::Frame::new(origin, z, x);
        let band = Band::linear(Tol::witness()).unwrap();
        let mut read = 0;
        for tan in [0.0, 1e-13, 1e-10, 1e-8, 1e-6, 1e-3, 0.1, 0.29] {
            for k in 0..24 {
                let turn = f64::from(k);
                let q = 2.15 + 0.13 * f64::from(k % 13);
                let x = origin + Vec3::new(q * turn.cos(), q * turn.sin(), 0.4 * turn.sin());
                for pull in [leant(tan, 0.4), -leant(tan, 0.4)] {
                    let Some(met) = roots_about(&frame, (3.0, 1.0), x, pull, band) else {
                        continue;
                    };
                    assert_eq!(met.len(), 2, "{tan} {k}");
                    for root in met {
                        let on = x + pull.get() * root - origin;
                        let off = (on.x.hypot(on.y) - 3.0).hypot(on.z) - 1.0;
                        // As far along the line as the surface is off it.
                        assert!(
                            off.abs() < 1e-2 * band.zero_width().at::<f64>(),
                            "{tan} {k}: {off}"
                        );
                    }
                    read += 1;
                }
            }
        }
        assert!(read > 300, "{read} lines were read");
    }    #[test]
    fn a_torus_leans_only_in_the_spans_said() {
        use core::f64::consts::{PI, TAU};
        for tan in [0.0, 1e-3, 0.1, 0.29] {
            for (lo, hi) in [(-PI, PI), (-0.3, 0.9), (2.0, 4.0), (5.0, 7.5), (-7.0, -5.0)] {
                for axis in [1.0, -1.0].map(|z| Vec3::new(0.0, 0.0, z)) {
                    let pull = leant(tan, 0.4);
                    let spans = self::spans(lo, hi, axis, pull);
                    let ends = spans;
                    let long: f64 = ends.iter().map(|(a, b)| b - a).sum();
                    assert!(long < PI + 2.0 * tan + 1e-12, "{long}");
                    for k in 0..=400 {
                        let v = lo + (hi - lo) * f64::from(k) / 400.0;
                        let leans = (0..48).any(|j| {
                            let round = TAU * f64::from(j) / 48.0 + 0.4;
                            let out = Vec3::new(round.cos(), round.sin(), 0.0);
                            let normal = (out * v.cos() + Vec3::new(0.0, 0.0, v.sin())) * axis.z;
                            normal.dot(pull.get()) > 1e-12
                        });
                        let held = ends.iter().any(|&(a, b)| a - 1e-9 <= v && v <= b + 1e-9);
                        assert!(held || !leans, "{tan} {axis:?} {v}: {ends:?}");
                    }
                }
            }
        }
    }}
