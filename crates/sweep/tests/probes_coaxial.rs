#![allow(clippy::all, clippy::pedantic, dead_code, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::f64::consts::{PI, TAU};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;

use super::screw_walls_cut_square::Pose;
use super::sections_swept_along_a_screw::{axis, outline, p2, tol, DEPTH, P, R};
use geom::surfaces::screw::general_routes_of;
use geom_core::{Point3, Vec3};
use profile::{ConstructedProfile, Open, Start};
use sweep::{screw_sweep, ScrewSection};
use topo::{AtRestBody, BooleanError, BooleanResult};

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn of(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.next() }
    pub fn pick(&mut self, n: usize) -> usize { (self.next() * n as f64) as usize % n }
}

pub fn pose(rng: &mut Rng, k: usize) -> Pose {
    match k {
        0 => Pose::upright(),
        1 => Pose::leaning(),
        _ => {
            let w = Vec3::new(rng.of(-1.0, 1.0), rng.of(-1.0, 1.0), rng.of(-1.0, 1.0)).normalize();
            let a = Vec3::new(rng.of(-1.0, 1.0), rng.of(-1.0, 1.0), rng.of(-1.0, 1.0)).normalize();
            let u = (a - w * a.dot(w)).normalize();
            let v = w.cross(u);
            let far = if k == 2 { 0.05 } else { 2.0 };
            Pose { o: Point3::new(rng.of(-far, far), rng.of(-far, far), rng.of(-far, far)), u, v, w }
        }
    }
}

/// A section, its climb, and the area of its flat section within a radius.
#[derive(Clone)]
pub enum Sec {
    /// `(r, h)` of a polyline outline, one climb long.
    Around(Vec<(f64, f64)>),
    /// `(r0, r1, h0, h1)` box beside the axis.
    Box(f64, f64, f64, f64),
    /// round wire centre r, radius
    Wire(f64, f64),
    /// polygon across, centred on the axis coordinates
    Across(Vec<(f64, f64)>),
}
fn poly_disc(at: &[(f64, f64)], rho: f64) -> f64 {
    // signed area of polygon within the disc about 0
    let mut sum = 0.0;
    let n = at.len();
    for k in 0..n {
        let (a, b) = (at[k], at[(k + 1) % n]);
        let d = (b.0 - a.0, b.1 - a.1);
        let (aa, bb, cc) = (d.0 * d.0 + d.1 * d.1, a.0 * d.0 + a.1 * d.1, a.0 * a.0 + a.1 * a.1 - rho * rho);
        let disc = bb * bb - aa * cc;
        let mut ts = vec![0.0];
        if disc > 0.0 {
            for t in [(-bb - disc.sqrt()) / aa, (-bb + disc.sqrt()) / aa] {
                if t > 0.0 && t < 1.0 { ts.push(t) }
            }
        }
        ts.push(1.0);
        for w in ts.windows(2) {
            let p = |t: f64| (a.0 + d.0 * t, a.1 + d.1 * t);
            let (x, y, m) = (p(w[0]), p(w[1]), p(0.5 * (w[0] + w[1])));
            if m.0.hypot(m.1) < rho {
                sum += 0.5 * (x.0 * y.1 - x.1 * y.0);
            } else {
                sum += 0.5 * rho * rho * (x.0 * y.1 - x.1 * y.0).atan2(x.0 * y.0 + x.1 * y.1);
            }
        }
    }
    sum
}
impl Sec {
    pub fn area_within(&self, climb: f64, rho: f64) -> f64 {
        match self {
            Sec::Around(at) => {
                let mut s = 0.0;
                for w in at.windows(2) {
                    let (a, b) = (w[0], w[1]);
                    // integral of min(r,rho)^2 dh, split where r passes rho
                    let mut ts = vec![0.0, 1.0];
                    if (a.0 - rho) * (b.0 - rho) < 0.0 { ts.insert(1, (rho - a.0) / (b.0 - a.0)); }
                    for t in ts.windows(2) {
                        let f = |t: f64| (a.0 + (b.0 - a.0) * t).min(rho);
                        let (x, y) = (f(t[0]), f(t[1]));
                        s += (b.1 - a.1) * (t[1] - t[0]) * (x * x + x * y + y * y) / 3.0;
                    }
                }
                PI * s / climb.abs()
            }
            Sec::Box(a, b, h0, h1) => PI * (rho.clamp(*a, *b).powi(2) - a * a) * (h1 - h0) / climb.abs(),
            Sec::Wire(c, r) => {
                // int 2 pi x * 2 sqrt(r^2-(x-c)^2), by x = c + r sin t
                let end = ((rho - c) / r).clamp(-1.0, 1.0).asin();
                let f = |t: f64| (c + r * t.sin()) * 2.0 * (r * t.cos()).powi(2);
                let n = 2000;
                let h = (end + PI / 2.0) / n as f64;
                let mut s = 0.0;
                for i in 0..=n {
                    let w = if i == 0 || i == n { 1.0 } else if i % 2 == 1 { 4.0 } else { 2.0 };
                    s += w * f(-PI / 2.0 + h * i as f64);
                }
                TAU * s * h / 3.0 / climb.abs()
            }
            Sec::Across(at) => poly_disc(at, rho),
        }
    }
    /// all corner radii
    pub fn radii(&self) -> (f64, f64) {
        let of = |v: &mut dyn Iterator<Item = f64>| v.fold((f64::INFINITY, 0.0f64), |(l, h), r| (l.min(r), h.max(r)));
        match self {
            Sec::Around(at) => of(&mut at.iter().map(|p| p.0)),
            Sec::Box(a, b, ..) => (*a, *b),
            Sec::Wire(c, r) => (c - r, c + r),
            Sec::Across(at) => {
                let far = at.iter().map(|p| p.0.hypot(p.1)).fold(0.0, f64::max);
                let n = at.len();
                let near = (0..n).map(|k| {
                    let (a, b) = (at[k], at[(k + 1) % n]);
                    let d = (b.0 - a.0, b.1 - a.1);
                    let t = (-(a.0 * d.0 + a.1 * d.1) / (d.0 * d.0 + d.1 * d.1)).clamp(0.0, 1.0);
                    (a.0 + d.0 * t).hypot(a.1 + d.1 * t)
                }).fold(f64::INFINITY, f64::min);
                (near, far)
            }
        }
    }
    pub fn sweep(&self, pose: &Pose, climb: f64, (from, to): (f64, f64)) -> AtRestBody<f64> {
        let turns = (to - from) / climb.abs();
        match self {
            Sec::Around(at) => {
                let chain = outline(at);
                let s = ScrewSection::Around { outline: &chain, plane: pose.along(from), axis: axis(0.0) };
                screw_sweep(s, climb, turns, tol()).unwrap_or_else(|e| panic!("sweep: {e}")).body
            }
            Sec::Box(a, b, h0, h1) => {
                let mut path = Open.at(p2(*a, *h0)).line_to(p2(*b, *h0), tol()).unwrap();
                for (x, y) in [(*b, *h1), (*a, *h1)] { path = path.line_to(p2(x, y), tol()).unwrap(); }
                let prof = ConstructedProfile::new(pose.along(from), vec![path.line_to(Start, tol()).unwrap().into()]).validate(tol()).unwrap();
                let s = ScrewSection::Beside { profile: &prof, axis: axis(0.0) };
                screw_sweep(s, climb, turns, tol()).unwrap_or_else(|e| panic!("sweep: {e}")).body
            }
            Sec::Wire(c, r) => {
                let round = profile::circle(p2(*c, 0.0), *r, tol()).unwrap();
                let prof = ConstructedProfile::new(pose.along(from), vec![round.loop_]).validate(tol()).unwrap();
                let s = ScrewSection::Beside { profile: &prof, axis: axis(0.0) };
                screw_sweep(s, climb, turns, tol()).unwrap_or_else(|e| panic!("sweep: {e}")).body
            }
            Sec::Across(at) => {
                let mut path = Open.at(p2(at[0].0, at[0].1)).line_to(p2(at[1].0, at[1].1), tol()).unwrap();
                for (x, y) in &at[2..] { path = path.line_to(p2(*x, *y), tol()).unwrap(); }
                let prof = ConstructedProfile::new(pose.square(from), vec![path.line_to(Start, tol()).unwrap().into()]).validate(tol()).unwrap();
                let s = ScrewSection::Across { profile: &prof, at: p2(0.0, 0.0) };
                screw_sweep(s, climb, turns, tol()).unwrap_or_else(|e| panic!("sweep: {e}")).body
            }
        }
    }
}

pub fn ok_body(body: &topo::BooleanBody<f64>, want: f64, bulk: f64) -> Result<String, String> {
    let b = &body.body;
    let mut notes = String::new();
    topo::validate_geometric(b, tol()).map_err(|e| format!("INVALID tier3 {:.200}", format!("{e:?}")))?;
    if let Err(e) = topo::validate_pseudomanifold(b, body.contacts(), tol()) { notes += &format!(" PSEUDO-UNDECIDED {:.150}", format!("{e:?}")); }
    let at = topo::test_support::pinned_resolution(tol());
    let m = topo::mass_properties(b, tol(), at).map_err(|e| format!("MASS-REFUSED {e}"))?;
    let v = m.enclosure.volume;
    if (v - want).abs() > 1e-7 * bulk + 3.0 * tol().eps() * m.enclosure.surface_area {
        return Err(format!("WRONG volume {v:.9e} want {want:.9e} ({:.2e})", v - want));
    }
    match mesh::tessellate(b, 0.015 * bulk.cbrt(), tol()) {
        Err(e) => notes += &format!(" MESH-REFUSED {e:.160}"),
        Ok(mesh) => {
            let mut open: std::collections::HashMap<(u32, u32), i64> = Default::default();
            let mut vol = 0.0;
            for t in mesh.patches.iter().flat_map(|p| &p.triangles) {
                let [a, b, c] = t.map(|i| mesh.positions[i as usize] - Point3::origin());
                vol += a.dot(b.cross(c)) / 6.0;
                for (i, j) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    *open.entry((i.min(j), i.max(j))).or_insert(0) += if i < j { 1 } else { -1 };
                }
            }
            if open.values().any(|n| *n != 0) { return Err("WRONG mesh open".into()); }
            if (vol - want).abs() > 0.05 * bulk.max(want) { return Err(format!("WRONG mesh volume {vol:.4e} want {want:.4e}")); }
        }
    }
    match step_export::step_string(b, &step_export::StepOptions::default(), tol()) {
        Err(e) => notes += &format!(" STEP-REFUSED {:.160}", format!("{e:?}")),
        Ok(s) => {
            let bodies = s.matches("MANIFOLD_SOLID_BREP").count() + s.matches("BREP_WITH_VOIDS(").count();
            if bodies != b.solids().count() { notes += &format!(" step solids {bodies}"); }
        }
    }
    let walls = b.faces().filter(|&(f, _)| b.face_surface(f).unwrap().screw().is_some()).count();
    Ok(format!("ok solids {} shells {} walls {walls}{notes}", b.solids().count(), b.shells().count()))
}

pub fn judged(op: impl FnOnce() -> Result<BooleanResult<f64>, BooleanError>, want: f64, bulk: f64) -> String {
    let t = Instant::now();
    let r = catch_unwind(AssertUnwindSafe(|| {
        let (r, general) = general_routes_of(op);
        let took = t.elapsed().as_secs_f64();
        let mut line = match r {
            Err(e) => format!("REFUSED {} | {:.260}", format!("{e:?}").chars().take(110).collect::<String>(), e.to_string()),
            Ok(BooleanResult::Empty) => if want.abs() < 1e-7 * bulk { "ok empty".into() } else { format!("WRONG empty want {want:e}") },
            Ok(BooleanResult::Body(b)) => {
                let (r, g2) = general_routes_of(|| ok_body(&b, want, bulk));
                let mut l = match r { Ok(s) => s, Err(s) => s };
                if !g2.is_empty() { l += &format!(" [general after {:?}]", g2.iter().collect::<std::collections::BTreeSet<_>>()); }
                l
            }
        };
        if !general.is_empty() { line += &format!(" [general {:?}]", general.iter().collect::<std::collections::BTreeSet<_>>()); }
        format!("{line} ({took:.1}+{:.1}s)", t.elapsed().as_secs_f64() - took)
    }));
    r.unwrap_or_else(|e| format!("PANIC {:.300}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()))
}

/// All six orders of the pair, against closed forms.
pub fn pair(what: &str, pose: &Pose, tool_pose: &Pose, sec: &Sec, climb: f64, (t0, t1): (f64, f64), rho: f64, (c0, c1): (f64, f64), few: bool) {
    let made = catch_unwind(AssertUnwindSafe(|| (sec.sweep(pose, climb, (t0, t1)), tool_pose.bar(rho, (c0, c1)))));
    let Ok((t, c)) = made else { println!("ROW {what}: scene unbuilt"); return };
    let (a, ar) = (sec.area_within(climb, 1e9), sec.area_within(climb, rho));
    let (vt, vc) = (a * (t1 - t0), PI * rho * rho * (c1 - c0));
    let ov = (t1.min(c1) - t0.max(c0)).max(0.0);
    let both = ar * ov;
    let bulk = vt.max(vc);
    let run = |name: &str, want: f64, op: &dyn Fn() -> Result<BooleanResult<f64>, BooleanError>| {
        println!("ROW {what} {name}: {}", judged(op, want, bulk));
    };
    run("T-C", vt - both, &|| topo::subtract(&t, &c, tol()));
    run("C-T", vc - both, &|| topo::subtract(&c, &t, tol()));
    run("T&C", both, &|| topo::intersect(&t, &c, tol()));
    run("T+C", vt + vc - both, &|| topo::union(&t, &c, tol()));
    if !few {
        run("C&T", both, &|| topo::intersect(&c, &t, tol()));
        run("C+T", vt + vc - both, &|| topo::union(&c, &t, tol()));
    }
}

pub fn m6_starts(slide: f64, n: usize) -> Vec<(f64, f64)> {
    let mut at = vec![];
    for k in 0..n {
        for (r, h) in [(R, 0.0), (R, 0.125), (R - DEPTH, 0.4375), (R - DEPTH, 0.6875)] {
            at.push((r, slide + (h + k as f64) * P));
        }
    }
    at.push((R, slide + n as f64 * P));
    at
}
/// A thread whose flank has a corner at 2.75e-3 and whose root and crest slope.
pub fn bent(slide: f64) -> Vec<(f64, f64)> {
    [(3.0, 0.0), (2.95, 0.15), (2.75, 0.3), (2.5, 0.42), (2.55, 0.6), (2.75, 0.8), (3.0, 1.0)].map(|(r, h)| (r * 1e-3, slide + h * P)).to_vec()
}

fn env(name: &str, or: f64) -> f64 { std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(or) }

#[test]
fn random_scenes() {
    let (seed, n) = (env("SEED", 1.0) as u64, env("N", 4.0) as usize);
    let only = std::env::var("KIND").ok().map(|s| s.parse::<usize>().unwrap());
    for i in 0..n {
        let mut rng = Rng(seed * 1000 + i as u64);
        let hand = if rng.next() < 0.5 { 1.0 } else { -1.0 };
        let kind = only.unwrap_or(rng.pick(6));
        let slide = rng.of(0.0, 1.0) * P;
        let (sec, climb) = match kind {
            0 => (Sec::Around(m6_starts(slide, 1)), P),
            1 => { let s = 2 + rng.pick(2); (Sec::Around(m6_starts(slide, s)), s as f64 * P) }
            2 => (Sec::Around(bent(slide)), P),
            3 => (Sec::Box(rng.of(2.0, 3.0) * 1e-3, rng.of(3.5, 4.5) * 1e-3, -0.3 * P, 0.4 * P), rng.of(1.0, 2.5) * P),
            4 => (Sec::Wire(rng.of(3.0, 5.0) * 1e-3, 0.45 * P), rng.of(1.1, 2.5) * P),
            _ => { let (x, y) = (rng.of(-1.0, 1.0) * 1e-3, rng.of(-1.0, 1.0) * 1e-3);
                   (Sec::Across([(-2.0e-3, -2.0e-3), (2.0e-3, -2.0e-3), (2.0e-3, 2.0e-3), (-2.0e-3, 2.0e-3)].map(|(a, b)| (a + x, b + y)).to_vec()), rng.of(8.0, 20.0) * 1e-3) }
        };
        let climb = climb * hand;
        let len = if kind == 5 { rng.of(0.1, 0.6) * climb.abs() } else { rng.of(0.4, 2.6) * climb.abs() };
        let (near, far) = sec.radii();
        let share = [0.02, 0.98, rng.next(), rng.next(), rng.next()][rng.pick(5)];
        let mut rho = near + share * (far - near);
        if kind == 2 && rng.next() < 0.3 { rho = 2.75e-3; }
        let end = |r: &mut Rng, h: f64, inward: f64| match r.pick(4) {
            0 => h, 1 => h + inward * r.of(0.1, 0.45) * len, 2 => h - inward * r.of(0.1, 1.0) * P, _ => h - inward * 0.6 * P };
        let (c0, c1) = match rng.pick(6) {
            0 => (len, len + 1e-3),
            1 => (-1e-3, 0.0),
            _ => (end(&mut rng, 0.0, 1.0), end(&mut rng, len, -1.0)),
        };
        let pk = rng.pick(4);
        let ps = pose(&mut rng, pk);
        let what = format!("s{seed}.{i} kind {kind} hand {hand} pose {pk} turns {:.2} rho {rho:.6e} share {share:.3} tool [{:.4},{:.4}] of {:.4}mm", len / climb.abs(), c0 * 1e3, c1 * 1e3, len * 1e3);
        // turn the tool so its seam stands elsewhere
        let a = rng.of(0.0, TAU);
        let turned = Pose { o: ps.o, u: ps.u * a.cos() + ps.v * a.sin(), v: ps.v * a.cos() - ps.u * a.sin(), w: ps.w };
        pair(&what, &ps, &turned, &sec, climb, (0.0, len), rho, (c0, c1), true);
    }
}

fn show(name: &str, want: f64, bulk: f64, op: impl FnOnce() -> Result<BooleanResult<f64>, BooleanError>) {
    println!("ROW {name}: {}", judged(op, want, bulk));
}

/// Claim 2: a tool's end off the thread's end by k eps, for a shank between, wider, thinner.
#[test]
fn ends_off_by_eps() {
    let eps = tol().eps();
    let pose = Pose::leaning();
    let sec = Sec::Around(m6_starts(0.3 * P, 1));
    let len = 1.3 * P;
    let t = sec.sweep(&pose, P, (0.0, len));
    let a = sec.area_within(P, 1.0);
    for rho in [2.8e-3, 3.4e-3, 2.2e-3] {
        let ar = sec.area_within(P, rho);
        for k in [-100.0, -20.0, -11.0, -5.0, -1.0, -0.5, -0.1, 0.0, 0.1, 0.5, 1.0, 5.0, 11.0, 20.0, 100.0] {
            let at = len + k * eps;
            let c = pose.bar(rho, (at, at + 1e-3));
            let (vt, vc) = (a * len, PI * rho * rho * 1e-3);
            let both = ar * (len - at).max(0.0);
            // a union past the band is of two solids
            show(&format!("end {k} eps rho {rho} T+C"), vt + vc - both, vt, || topo::union(&t, &c, tol()));
            show(&format!("end {k} eps rho {rho} T-C"), vt - both, vt, || topo::subtract(&t, &c, tol()));
            show(&format!("end {k} eps rho {rho} T&C"), both, vt, || topo::intersect(&t, &c, tol()));
        }
    }
}

/// Claim 2: the cylinder's axis off the thread's.
#[test]
fn axes_off_by_eps() {
    let eps = tol().eps();
    let pose = Pose::leaning();
    let sec = Sec::Around(m6_starts(0.3 * P, 1));
    let len = 1.3 * P;
    let t = sec.sweep(&pose, P, (0.0, len));
    let a = sec.area_within(P, 1.0);
    let rho = 2.8e-3;
    let ar = sec.area_within(P, rho);
    for tilt in [false, true] {
        for k in [0.1, 0.3, 0.9, 1.1, 3.0, 9.0, 11.0, 30.0, 1e3] {
            let off = k * eps;
            let (o, w) = if tilt { (pose.o, (pose.w + pose.u * (off / len)).normalize()) } else { (pose.o + pose.u * off, pose.w) };
            let u = (pose.u - w * pose.u.dot(w)).normalize();
            let p = Pose { o, u, v: w.cross(u), w };
            let (c0, c1) = (-0.5 * P, len + 0.5 * P);
            let c = p.bar(rho, (c0, c1));
            show(&format!("axis tilt {tilt} {k} eps T-C"), (a - ar) * len, a * len, || topo::subtract(&t, &c, tol()));
            show(&format!("axis tilt {tilt} {k} eps T&C"), ar * len, a * len, || topo::intersect(&t, &c, tol()));
            // joined at the end with a shank
            let s = p.bar(rho, (len, len + 1e-3));
            show(&format!("axis tilt {tilt} {k} eps shank"), a * len + PI * rho * rho * 1e-3, a * len, || topo::union(&t, &s, tol()));
        }
    }
}

/// Claim 2: parts that only touch the end's plane: off-axis bars, square heads, leaning ones.
#[test]
fn touching_heads() {
    for (pk, sec, climb, len) in [
        (0, Sec::Around(m6_starts(0.3 * P, 1)), P, 1.3 * P),
        (1, Sec::Box(2.5e-3, 3.5e-3, -0.3 * P, 0.4 * P), -1.7 * P, 1.1 * P),
        (0, Sec::Across(vec![(-2.0e-3, -1.5e-3), (2.2e-3, -1.5e-3), (2.2e-3, 2.0e-3), (-2.0e-3, 2.0e-3)]), 10e-3, 2e-3),
    ] {
        let mut rng = Rng(5);
        let pose = pose(&mut rng, pk);
        let t = sec.sweep(&pose, climb, (0.0, len));
        let v = sec.area_within(climb, 1e9) * len;
        let name = match sec { Sec::Around(_) => "around", Sec::Box(..) => "beside", _ => "across" };
        for off in [0.0, 0.4e-3, 2.0e-3] {
            let p = Pose { o: pose.o + pose.u * off, u: pose.u, v: pose.v, w: pose.w };
            for rho in [1.0e-3, 2.8e-3, 4.6e-3] {
                let c = p.bar(rho, (len, len + 1e-3));
                let vc = PI * rho * rho * 1e-3;
                show(&format!("{name} head off {off} rho {rho} union"), v + vc, v, || topo::union(&t, &c, tol()));
                show(&format!("{name} head off {off} rho {rho} less"), v, v, || topo::subtract(&t, &c, tol()));
                let c = p.bar(rho, (-1e-3, 0.0));
                show(&format!("{name} foot off {off} rho {rho} union"), v + vc, v, || topo::union(&c, &t, tol()));
            }
            let c = p.plate((len, len + 1e-3));
            show(&format!("{name} plate off {off} union"), v + 1e-7, v, || topo::union(&t, &c, tol()));
        }
        // a plate that touches the end's plane along an edge and leans up by a little
        for lean in [1e-7, 1e-6, 1e-5, 1e-3, 0.2] {
            // hinge at u = 0 in the end's plane: half of it dips under by 5e-3*lean
            let w = (pose.w + pose.u * lean).normalize();
            let u = (pose.u - w * pose.u.dot(w)).normalize();
            let base = pose.o + pose.w * len;
            // raise so that its lowest corner is in the plane
            let p = Pose { o: base - u * (-5e-3 * 1.0) , u, v: w.cross(u), w };
            let p = Pose { o: p.o + pose.w * ((base - (p.o - u * 5e-3)).dot(pose.w)), ..p };
            let c = p.plate((0.0, 1e-3));
            let low = [(-5e-3, 0.0), (5e-3, 0.0)].map(|(a, _)| (p.o + p.u * a - base).dot(pose.w));
            show(&format!("{name} leaning plate {lean} low {:.1e} {:.1e} union", low[0], low[1]), v + 1e-7, v, || topo::union(&t, &c, tol()));
            show(&format!("{name} leaning plate {lean} less"), v, v, || topo::subtract(&t, &c, tol()));
        }
    }
}

/// Grooves: a ring about the thread between two heights within it, both sides of the radius, on
/// sections whose wall passes the radius twice.
#[test]
fn grooves() {
    let which = std::env::var("KIND").ok();
    for (name, sec, climb, len, rho) in [
        ("m6", Sec::Around(m6_starts(0.3 * P, 1)), P, 2.2 * P, 2.8e-3),
        ("wire", Sec::Wire(4.0e-3, 0.45 * P), 1.6 * P, 2.4 * P, 4.2e-3),
        ("wire in", Sec::Wire(4.0e-3, 0.45 * P), -1.6 * P, 2.4 * P, 3.8e-3),
        ("bent corner", Sec::Around(bent(0.3 * P)), -P, 2.2 * P, 2.75e-3),
        ("box", Sec::Box(2.5e-3, 3.5e-3, -0.3 * P, 0.4 * P), 1.7 * P, 2.2 * P, 3.0e-3),
        ("across", Sec::Across(vec![(-2.0e-3, -1.5e-3), (2.2e-3, -1.5e-3), (2.2e-3, 2.0e-3), (-2.0e-3, 2.0e-3)]), 10e-3, 4e-3, 2.1e-3),
    ] {
        if which.as_ref().is_some_and(|w| w != name) { continue }
        let pose = Pose::leaning();
        let t = sec.sweep(&pose, climb, (0.0, len));
        let (a, ar) = (sec.area_within(climb, 1e9), sec.area_within(climb, rho));
        let v = a * len;
        for (h0, h1) in [(0.3 * len, 0.6 * len), (0.45 * len, 0.5 * len), (0.0, 0.5 * len), (0.4 * len, len)] {
            let bar = pose.bar(rho, (h0, h1));
            let what = format!("{name} groove [{h0:.2e},{h1:.2e}]");
            show(&format!("{what} less bar"), v - ar * (h1 - h0), v, || topo::subtract(&t, &bar, tol()));
            show(&format!("{what} with bar"), ar * (h1 - h0), v, || topo::intersect(&t, &bar, tol()));
            show(&format!("{what} joined bar"), v + (PI * rho * rho - ar) * (h1 - h0), v, || topo::union(&t, &bar, tol()));
            show(&format!("{what} bar less"), (PI * rho * rho - ar) * (h1 - h0), v, || topo::subtract(&bar, &t, tol()));
            let bore = pose.bar(rho, (-1e-2, 2e-2));
            let wide = pose.bar(8.0e-3, (h0, h1));
            let Ok(BooleanResult::Body(ring)) = topo::subtract(&wide, &bore, tol()) else { continue };
            show(&format!("{what} less ring"), v - (a - ar) * (h1 - h0), v, || topo::subtract(&t, &ring.body, tol()));
        }
    }
}

/// Claim 1/4: cuts one after another: turned down to two radii over different lengths, then bored.
#[test]
fn stepped_cuts() {
    let sec = Sec::Around(m6_starts(0.3 * P, 1));
    for (pose, climb) in [(Pose::upright(), P), (Pose::leaning(), -P)] {
        let len = 2.5 * P;
        let mut body = sec.sweep(&pose, climb, (0.0, len));
        let a = |r: f64| sec.area_within(climb, r);
        let mut want = a(1.0) * len;
        let bulk = want;
        // (radius kept within, heights) turned; each shallower than the last ones or deeper
        let mut lens: Vec<(f64, f64, f64)> = vec![(0.0, len, 1.0)];
        for (rho, h0, h1) in [(2.9e-3, 0.5 * P, 1.7 * P), (2.75e-3, 0.9 * P, 1.2 * P), (2.6e-3, 1.4 * P, 2.1 * P), (2.95e-3, 0.2 * P, 0.4 * P)] {
            let bore = pose.bar(rho, (-1e-2, 2e-2));
            let wide = pose.bar(5.0e-3, (h0, h1));
            let Ok(BooleanResult::Body(ring)) = topo::subtract(&wide, &bore, tol()) else { panic!() };
            let mut next = vec![];
            for (x, y, r) in lens {
                for (p, q, r) in [(x, y.min(h0), r), (x.max(h0), y.min(h1), r.min(rho)), (x.max(h1), y, r)] {
                    if q > p { next.push((p, q, r)) }
                }
            }
            lens = next;
            want = lens.iter().map(|(x, y, r)| (y - x) * a(*r)).sum();
            show(&format!("step climb {climb} to {rho} over [{h0:.1e},{h1:.1e}]"), want, bulk, || topo::subtract(&body, &ring.body, tol()));
            match topo::subtract(&body, &ring.body, tol()) { Ok(BooleanResult::Body(b)) => body = b.body, _ => break }
        }
        let bore = pose.bar(2.52e-3, (-1e-2, 2e-2));
        show(&format!("step climb {climb} bored"), want - a(2.52e-3) * len, bulk, || topo::subtract(&body, &bore, tol()));
    }
}

/// Claim 7: radii k eps or a fixed gap off the crest's, the root's and a corner's.
#[test]
fn radii_beside_the_corners() {
    let eps = tol().eps();
    let pose = Pose::leaning();
    let len = 1.4 * P;
    for (name, sec, at) in [
        ("m6 crest", Sec::Around(m6_starts(0.3 * P, 1)), R),
        ("m6 root", Sec::Around(m6_starts(0.3 * P, 1)), R - DEPTH),
        ("bent corner", Sec::Around(bent(0.3 * P)), 2.75e-3),
        ("bent peak", Sec::Around(bent(0.3 * P)), 3.0e-3),
        ("box out", Sec::Box(2.5e-3, 3.5e-3, -0.3 * P, 0.4 * P), 3.5e-3),
    ] {
        let climb = if name == "box out" { 1.7 * P } else { P };
        let t = sec.sweep(&pose, climb, (0.0, len));
        let a = sec.area_within(climb, 1e9);
        for k in [-1e4, -1e3, -100.0, -30.0, -12.0, -5.0, -1.0, -0.2, 0.0, 0.2, 1.0, 5.0, 12.0, 30.0, 100.0, 1e3, 1e4] {
            let rho = at + k * eps;
            let ar = sec.area_within(climb, rho);
            let c = pose.bar(rho, (-0.5 * P, len + 0.5 * P));
            let bulk = a * len;
            show(&format!("{name} {k} eps T-C"), (a - ar) * len, bulk, || topo::subtract(&t, &c, tol()));
            show(&format!("{name} {k} eps T&C"), ar * len, bulk, || topo::intersect(&t, &c, tol()));
            let s = pose.bar(rho, (len, len + 1e-3));
            show(&format!("{name} {k} eps shank"), a * len + PI * rho * rho * 1e-3, bulk, || topo::union(&t, &s, tol()));
        }
    }
}

/// Claim 5: points asked of bodies with a hollow, with two threads, with faces farther out.
#[test]
fn points_past_faces() {
    use topo::SolidContainment::{In, OnBoundary, Out};
    let eps = tol().eps();
    let band = geom_core::Band::new(eps, 10.0 * eps).unwrap();
    let sec = Sec::Around(m6_starts(0.3 * P, 1));
    let pose = Pose::leaning();
    let body = |r: Result<BooleanResult<f64>, BooleanError>| match r { Ok(BooleanResult::Body(b)) => b.body, Ok(_) => panic!("empty"), Err(e) => panic!("{e}") };
    let len = 2.0 * P;
    let slice = |q: Point3<f64>, pose: &Pose| { let d = q - pose.o; (d.dot(pose.u), d.dot(pose.v), d.dot(pose.w)) };
    // whether a point is in the thread: by the outline's radius at the untwisted height
    let in_thread = |(x, y, h): (f64, f64, f64), climb: f64, from: f64, to: f64| -> Option<bool> {
        let r = x.hypot(y);
        if h < from - 1e-6 || h > to + 1e-6 { return Some(false) }
        if h < from + 1e-6 || h > to - 1e-6 { return None }
        let turn = y.atan2(x) / TAU;
        let z = (((h - from) - climb * turn - 0.3 * P) / P).rem_euclid(1.0);
        let pts = [(0.0, R), (0.125, R), (0.4375, R - DEPTH), (0.6875, R - DEPTH), (1.0, R)];
        let k = (0..4).find(|&k| z <= pts[k + 1].0).unwrap();
        let s = (z - pts[k].0) / (pts[k + 1].0 - pts[k].0);
        let edge = pts[k].1 + s * (pts[k + 1].1 - pts[k].1);
        if (r - edge).abs() < 2e-6 { None } else { Some(r < edge) }
    };
    let off = Pose { o: pose.o + pose.u * 9.0e-3, u: pose.u, v: pose.v, w: pose.w };
    let hollow = {
        // a block with a closed threaded cavity
        let t = sec.sweep(&pose, P, (0.0, len));
        body(topo::subtract(&pose.bar(5.0e-3, (-1e-3, len + 1e-3)), &t, tol()))
    };
    let two = {
        let a = sec.sweep(&pose, P, (0.0, len));
        let b = sec.sweep(&off, -P, (0.0, len));
        let base = Pose { o: pose.o + pose.u * 4.5e-3, u: pose.u, v: pose.v, w: pose.w };
        let plate = base.bar(9.0e-3, (-1e-3, 0.0));
        body(topo::union(&body(topo::union(&plate, &a, tol())), &b, tol()))
    };
    let two_holes = {
        let a = sec.sweep(&pose, P, (-P, len + P));
        let b = sec.sweep(&off, -P, (-P, len + P));
        let base = Pose { o: pose.o + pose.u * 4.5e-3, u: pose.u, v: pose.v, w: pose.w };
        let plate = base.bar(9.0e-3, (0.0, len));
        body(topo::subtract(&body(topo::subtract(&plate, &a, tol())), &b, tol()))
    };
    let mut rng = Rng(77);
    let (mut bad, mut none, mut right) = (0, 0, 0);
    for i in 0..1500 {
        let q = pose.o + pose.u * rng.of(-6e-3, 15e-3) + pose.v * rng.of(-10e-3, 10e-3) + pose.w * rng.of(-1.5e-3, len + 1.5e-3);
        let a = slice(q, &pose);
        let b = slice(q, &off);
        let mid = (a.0 - 4.5e-3).hypot(a.1);
        let near = |x: f64, y: f64| (x - y).abs() < 1e-6;
        if near(a.2, 0.0) || near(a.2, len) || near(a.2, -1e-3) || near(a.2, len + 1e-3) || near(mid, 9e-3) || near(a.0.hypot(a.1), 5e-3) { continue }
        for (name, body, want) in [
            ("hollow", &hollow, in_thread(a, P, 0.0, len).map(|t| a.0.hypot(a.1) < 5e-3 && a.2 > -1e-3 && a.2 < len + 1e-3 && !t)),
            ("two", &two, in_thread(a, P, 0.0, len).zip(in_thread(b, -P, 0.0, len)).map(|(x, y)| x || y || (mid < 9e-3 && a.2 > -1e-3 && a.2 < 0.0))),
            ("holes", &two_holes, in_thread(a, P, -P, len + P).zip(in_thread(b, -P, -P, len + P)).map(|(x, y)| mid < 9e-3 && a.2 > 0.0 && a.2 < len && !x && !y)),
        ] {
            let Some(want) = want else { continue };
            match topo::point_in_solid(body, q, band, tol()) {
                Ok(In) if want => right += 1,
                Ok(Out) if !want => right += 1,
                Ok(OnBoundary) | Ok(In) | Ok(Out) => { bad += 1; println!("ROW point {i} {name} WRONG want in={want} at {a:?} {b:?}") }
                Err(e) => { none += 1; if none < 6 { println!("ROW point {i} {name} undecided {e:?}") } }
            }
        }
    }
    println!("ROW points right {right} wrong {bad} undecided {none}");
}

/// One scene, stage by stage with its time: SCENE = name of a section, RHO, H0, H1, LEN (mm), OP.
#[test]
fn staged() {
    let mm = |n: &str, or: f64| env(n, or) * 1e-3;
    let slide = env("SLIDE", 0.3) * P;
    let name = std::env::var("SCENE").unwrap_or("m6".into());
    let (sec, climb) = match name.as_str() {
        "m6" => (Sec::Around(m6_starts(slide, 1)), P),
        "wire" => (Sec::Wire(4.0e-3, 0.45 * P), 1.6 * P),
        "bent" => (Sec::Around(bent(slide)), P),
        "iso" => { let (d, p) = (mm("D", 8.0), mm("PITCH", 1.0)); let k = env("STARTS", 1.0); (Sec::Around(iso(d, p, slide / P, k as usize)), k * p) }
        "box" => (Sec::Box(2.5e-3, 3.5e-3, -0.3 * P, 0.4 * P), 1.7 * P),
        "rect" => (Sec::Across(vec![(-2.0e-3, -1.5e-3), (2.2e-3, -1.5e-3), (2.2e-3, 2.0e-3), (-2.0e-3, 2.0e-3)]), 10e-3),
        "square" => (Sec::Across(vec![(-2.0e-3, -2.0e-3), (2.0e-3, -2.0e-3), (2.0e-3, 2.0e-3), (-2.0e-3, 2.0e-3)]), 20e-3),
        _ => panic!(),
    };
    let climb = climb * env("HAND", 1.0) * env("CLIMB", 1.0);
    let pose = if env("LEAN", 0.0) > 0.0 { Pose::leaning() } else { Pose::upright() };
    let (len, rho, h0, h1) = (mm("LEN", 2.0), mm("RHO", 2.8), mm("H0", -1.0), mm("H1", 3.0));
    let t0 = Instant::now();
    let t = sec.sweep(&pose, climb, (0.0, len));
    let c = pose.bar(rho, (h0, h1));
    println!("ROW scene built {:.2}s", t0.elapsed().as_secs_f64());
    if env("BARE", 0.0) > 0.0 { println!("ROW bare pseudo {:.200}", format!("{:?}", topo::validate_pseudomanifold(&t, &Default::default(), tol()))); }
    let op = std::env::var("OP").unwrap_or("T-C".into());
    let (r, g) = general_routes_of(|| match op.as_str() {
        "T-C" => topo::subtract(&t, &c, tol()), "C-T" => topo::subtract(&c, &t, tol()),
        "T&C" => topo::intersect(&t, &c, tol()), "C&T" => topo::intersect(&c, &t, tol()),
        "T+C" => topo::union(&t, &c, tol()), _ => topo::union(&c, &t, tol()) });
    println!("ROW op {op} {:.2}s general {g:?}", t0.elapsed().as_secs_f64());
    let b = match r { Err(e) => { println!("ROW refused {e:?}\nROW says {e}"); return } Ok(BooleanResult::Empty) => { println!("ROW empty"); return } Ok(BooleanResult::Body(b)) => b };
    println!("ROW tier3 {:.300} {:.2}s", format!("{:?}", topo::validate_geometric(&b.body, tol())), t0.elapsed().as_secs_f64());
    let ov = (len.min(h1) - h0.max(0.0)).max(0.0);
    let (a, ar, d) = (sec.area_within(climb, 1e9), sec.area_within(climb, rho), PI * rho * rho);
    let want = match op.as_str() { "T-C" => a * len - ar * ov, "C-T" => d * (h1 - h0) - ar * ov, "T&C" | "C&T" => ar * ov, _ => a * len + d * (h1 - h0) - ar * ov };
    match topo::mass_properties(&b.body, tol(), topo::test_support::pinned_resolution(tol())) {
        Ok(m) => println!("ROW volume {:.9e} want {want:.9e} {:.2}s", m.enclosure.volume, t0.elapsed().as_secs_f64()),
        Err(e) => println!("ROW mass refused {e} {:.2}s", t0.elapsed().as_secs_f64()),
    }
    let (r, g) = general_routes_of(|| mesh::tessellate(&b.body, env("TESS", 5.0e-5), tol()).map(|m| m.positions.len()));
    println!("ROW mesh {r:?} {g:?} {:.2}s", t0.elapsed().as_secs_f64());
    let s = step_export::step_string(&b.body, &step_export::StepOptions::default(), tol()).map(|s| s.len());
    println!("ROW step {s:?} {:.2}s", t0.elapsed().as_secs_f64());
}

impl Sec {
    fn scaled(&self, s: f64) -> Self {
        let f = |v: &Vec<(f64, f64)>| v.iter().map(|&(a, b)| (a * s, b * s)).collect::<Vec<_>>();
        match self {
            Sec::Around(v) => Sec::Around(f(v)),
            Sec::Across(v) => Sec::Across(f(v)),
            Sec::Box(a, b, c, d) => Sec::Box(a * s, b * s, c * s, d * s),
            Sec::Wire(a, b) => Sec::Wire(a * s, b * s),
        }
    }
}
/// An ISO outline of diameter `d`, pitch `p` (metres), `n` starts.
fn iso(d: f64, p: f64, slide: f64, n: usize) -> Vec<(f64, f64)> {
    let (c, r) = (0.5 * d, 0.5 * d - DEPTH / P * p);
    let mut at = vec![];
    for k in 0..n { for (x, h) in [(c, 0.0), (c, 0.125), (r, 0.4375), (r, 0.6875)] { at.push((x, (slide + h + k as f64) * p)); } }
    at.push((c, (slide + n as f64) * p));
    at
}

/// Second reading: ends at knots of the wall (parts of a turn), ISO sizes, scales, every pose, any
/// start, sections with a narrow dip, radii near tangent.
#[test]
fn second() {
    let (seed, n) = (env("SEED", 1.0) as u64, env("N", 1.0) as usize);
    let only = std::env::var("KIND").ok().map(|s| s.parse::<usize>().unwrap());
    for i in 0..n {
        let mut rng = Rng(7_000_000 + seed * 1000 + i as u64);
        let hand = if rng.next() < 0.5 { 1.0 } else { -1.0 };
        let kind = only.unwrap_or(rng.pick(8));
        let slide = if rng.next() < 0.2 { [0.0, 0.25, 0.5, 0.75][rng.pick(4)] } else { rng.next() };
        let mut scale = 1.0;
        let mut note = String::new();
        let (sec, climb) = match kind {
            0 | 1 => {
                let s = [(3.0, 0.5), (4.0, 0.7), (5.0, 0.8), (6.0, 1.0), (8.0, 1.25), (8.0, 1.0), (10.0, 1.5), (12.0, 1.75), (10.0, 1.0), (16.0, 1.5), (20.0, 2.5)][rng.pick(11)];
                let k = 1 + if rng.next() < 0.3 { 1 + rng.pick(2) } else { 0 };
                note = format!("M{}x{} starts {k}", s.0, s.1);
                (Sec::Around(iso(s.0 * 1e-3, s.1 * 1e-3, slide, k)), k as f64 * s.1 * 1e-3)
            }
            2 => { scale = [0.1, 0.3, 10.0, 100.0, 1000.0][rng.pick(5)]; (Sec::Around(iso(6e-3, 1e-3, slide, 1)), P) }
            // a dip of the crest, a hair wide
            3 => {
                let w = [0.05, 0.01, 1e-3, 3e-4][rng.pick(4)]; let deep = rng.of(0.1, 0.4) * 1e-3; let up = rng.of(0.1, 0.8);
                note = format!("dip {w} P deep {deep:.3e}");
                (Sec::Around([(3.0e-3, 0.0), (3.0e-3, up), (3.0e-3 - deep, up + 0.5 * w), (3.0e-3, up + w), (3.0e-3, 1.0)].map(|(r, h)| (r, (slide + h) * P)).to_vec()), P)
            }
            // sides that turn back at their middles, radius near the turning
            4 | 5 => {
                let (a, b, x) = (rng.of(1.5, 2.5) * 1e-3, rng.of(1.5, 2.5) * 1e-3, rng.of(-0.6, 0.6) * 1e-3);
                (Sec::Across(vec![(-a + x, -b), (a + x, -b), (a + x, b), (-a + x, b)]), rng.of(6.0, 20.0) * 1e-3)
            }
            // a slot a hair wide in a square bar's side
            6 => {
                let w = [0.1, 0.02, 2e-3][rng.pick(3)] * 1e-3; let y = rng.of(-1.0, 1.0) * 1e-3; let d = rng.of(0.2, 0.9) * 1e-3;
                note = format!("slot {w:.1e} at {y:.3e} deep {d:.3e}");
                (Sec::Across(vec![(-2e-3, -2e-3), (2e-3, -2e-3), (2e-3, y - w / 2.0), (2e-3 - d, y - w / 2.0), (2e-3 - d, y + w / 2.0), (2e-3, y + w / 2.0), (2e-3, 2e-3), (-2e-3, 2e-3)]), rng.of(8.0, 20.0) * 1e-3)
            }
            _ => (Sec::Wire(rng.of(3.0, 5.0) * 1e-3, 0.45 * P), rng.of(1.1, 2.5) * P),
        };
        let sec = sec.scaled(scale);
        let climb = climb * hand * scale;
        let c = climb.abs();
        let turns = match kind { 4..=6 => [0.25, 0.5, 0.4, 1.0][rng.pick(4)], _ => [1.0, 1.5, 2.0, 2.25, 3.0, 4.0, rng.of(0.6, 3.0)][rng.pick(7)] };
        let len = turns * c;
        let (near, far) = sec.radii();
        let share = match kind {
            3 | 6 => rng.of(0.5, 0.999),
            4 | 5 => [1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 0.1, rng.next()][rng.pick(7)],
            _ => [0.01, 0.99, 1.0 / 3.0, 0.5, rng.next(), rng.next()][rng.pick(6)],
        };
        let rho = near + share * (far - near);
        let part = [0.25, 0.5, 1.0, 0.125, 1.0 / 3.0, 1.0][rng.pick(6)] * c;
        let whole = |r: &mut Rng| (1 + r.pick(((len / part).ceil() as usize).max(2) - 1)) as f64 * part;
        let (c0, c1) = match rng.pick(5) {
            0 => (-0.7 * c, whole(&mut rng)),
            1 => (whole(&mut rng), len + 0.7 * c),
            2 => (0.0, whole(&mut rng)),
            3 => { let a = whole(&mut rng); (a, a + part) }
            _ => { let a = rng.of(1e-8, 2e-6) * [1.0, -1.0][rng.pick(2)]; (-0.7 * c, whole(&mut rng) + a) }
        };
        let pk = rng.pick(4);
        let ps = pose(&mut rng, pk);
        let a = if rng.next() < 0.4 { 0.25 * PI * rng.pick(8) as f64 } else { rng.of(0.0, TAU) };
        let turned = Pose { o: ps.o, u: ps.u * a.cos() + ps.v * a.sin(), v: ps.v * a.cos() - ps.u * a.sin(), w: ps.w };
        let what = format!("x{seed}.{i} kind {kind} {note} scale {scale} hand {hand} pose {pk} turns {turns:.3} slide {slide:.3} rho {rho:.6e} share {share:.1e} tool [{:.5},{:.5}] of {turns:.3} turns", c0 / c, c1 / c);
        pair(&what, &ps, &turned, &sec, climb, (0.0, len), rho, (c0, c1), true);
    }
}

/// Second reading, item 5: a crest that all but keeps one radius, and a cylinder in its reach.
#[test]
fn near_one_radius() {
    for tilt in [0.0, 1e-9, 5e-9, 2e-8, 1e-7, 1e-6, 1e-5] {
        for (name, pose) in [("up", Pose::upright()), ("lean", Pose::leaning())] {
            // rises by tilt, falls back, so a middle radius is met twice
            let sec = Sec::Around([(3.0e-3, 0.3), (3.0e-3 + tilt, 0.5), (3.0e-3, 0.7), (2.5e-3, 0.8), (2.5e-3, 1.1), (3.0e-3, 1.3)].map(|(r, h)| (r, h * P)).to_vec());
            let Ok(t) = catch_unwind(AssertUnwindSafe(|| sec.sweep(&pose, P, (0.0, 1.5 * P)))) else { println!("ROW near {tilt:e} {name}: unbuilt"); continue };
            let v = sec.area_within(P, 1e9) * 1.5 * P;
            for at in [-1e-6, 0.0, 0.5 * tilt, tilt, tilt + 1e-6] {
                let rho = 3.0e-3 + at;
                let ar = sec.area_within(P, rho) * 1.5 * P;
                let shank = pose.bar(rho, (1.5 * P, 2.5 * P));
                let bore = pose.bar(rho, (-P, 2.5 * P));
                let k = Instant::now();
                show(&format!("near {tilt:e} {name} at {at:e} shank"), v + PI * rho * rho * P, v, || topo::union(&t, &shank, tol()));
                show(&format!("near {tilt:e} {name} at {at:e} within"), ar, v, || topo::intersect(&t, &bore, tol()));
                show(&format!("near {tilt:e} {name} at {at:e} bored"), v - ar, v, || topo::subtract(&t, &bore, tol()));
                println!("ROW took {:.1}", k.elapsed().as_secs_f64());
            }
        }
    }
}
