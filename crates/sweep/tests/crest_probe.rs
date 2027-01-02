//! Throwaway probe of the crest's review. One binary, built on the head and on main.
#![allow(clippy::all, unused, warnings)]
use core::f64::consts::{PI, TAU};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};

use geom_core::{Band, Point2, Point3, Tol, Vec2, Vec3};
use profile::{ConstructedProfile, PlanarChain, SketchPlane, Start, ValidatedProfile, start};
use rayon::prelude::*;
use sweep::{ExtrudeSide, Extrusion, RevolveAxis, ScrewExtent, ScrewSection, screw_sweep};
use topo::{AtRestBody, BooleanError, BooleanResult, SolidContainment};

type B = AtRestBody<f64>;
fn tol() -> Tol { Tol::witness() }
fn p2(x: f64, y: f64) -> Point2<f64> { Point2::new(x, y) }

#[derive(Clone, Copy, Debug)]
struct Pose { o: Point3<f64>, u: Vec3<f64>, v: Vec3<f64>, w: Vec3<f64> }
struct Rng(u64);
impl Rng {
    fn n(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.n() }
    fn of<T: Copy>(&mut self, v: &[T]) -> T { v[(self.n() * v.len() as f64) as usize] }
}
impl Pose {
    fn upright() -> Self { Self { o: Point3::new(0.0, 0.0, 0.0), u: Vec3::new(1.0, 0.0, 0.0), v: Vec3::new(0.0, 1.0, 0.0), w: Vec3::new(0.0, 0.0, 1.0) } }
    fn random(g: &mut Rng, far: f64) -> Self {
        let mut a = Vec3::new(g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0));
        a = a / a.norm();
        let b = Vec3::new(g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0));
        let v = a.cross(b); let v = v / v.norm();
        let w = a.cross(v);
        Self { o: Point3::new(g.r(-far, far), g.r(-far, far), g.r(-far, far)), u: a, v, w }
    }
    fn along(&self, h: f64) -> SketchPlane<f64> { sweep::test_support::sketch_from_axes(self.o + self.w * h, self.u, self.w, tol()) }
    fn square(&self, h: f64) -> SketchPlane<f64> { sweep::test_support::sketch_from_axes(self.o + self.w * h, self.u, self.v, tol()) }
    fn poly(&self, at: &[(f64, f64)], plane: SketchPlane<f64>) -> ValidatedProfile<f64> {
        let mut p = start(p2(at[0].0, at[0].1)).line_to(p2(at[1].0, at[1].1), tol()).unwrap();
        for &(x, y) in &at[2..] { p = p.line_to(p2(x, y), tol()).unwrap(); }
        ConstructedProfile::new(plane, vec![p.line_to(Start, tol()).unwrap().into()]).validate(tol()).unwrap()
    }
    fn plate(&self, a: f64, (from, to): (f64, f64)) -> B {
        let p = self.poly(&[(-a, -a), (a, -a), (a, a), (-a, a)], self.square(from));
        sweep::extrude(&p, Extrusion::straight(to - from, ExtrudeSide::Along), tol()).unwrap().body
    }
    fn bar(&self, r: f64, (from, to): (f64, f64)) -> B {
        let c = profile::circle(p2(0.0, 0.0), r, tol()).unwrap();
        let p = ConstructedProfile::new(self.square(from), vec![c.loop_]).validate(tol()).unwrap();
        sweep::extrude(&p, Extrusion::straight(to - from, ExtrudeSide::Along), tol()).unwrap().body
    }
    fn at(&self, r: f64, th: f64, h: f64) -> Point3<f64> { self.o + self.u * (r * th.cos()) + self.v * (r * th.sin()) + self.w * h }
}
fn bar_v(r: f64, h: f64) -> f64 { PI * r * r * h }
fn axis() -> RevolveAxis<f64> { RevolveAxis { origin: p2(0.0, 0.0), dir: Vec2::new(0.0, 1.0) } }

/// An outline over one climb, (r, h), last = first one climb on.
#[derive(Clone, Debug)]
struct Sec { at: Vec<(f64, f64)>, climb: f64 }
impl Sec {
    fn iso(crest: f64, p: f64, slide: f64, starts: usize) -> Self {
        let root = crest - 0.541_265_877 * p;
        let mut at = vec![];
        for k in 0..starts {
            let b = slide + k as f64;
            at.extend([(crest, b * p), (crest, (b + 0.125) * p), (root, (b + 0.4375) * p), (root, (b + 0.6875) * p)]);
        }
        at.push((crest, (slide + starts as f64) * p));
        Self { at, climb: starts as f64 * p }
    }
    fn min(&self) -> f64 { self.at.iter().map(|a| a.0).fold(9.0, f64::min) }
    fn max(&self) -> f64 { self.at.iter().map(|a| a.0).fold(0.0, f64::max) }
    /// volume for each climb inside radius rho
    fn within(&self, rho: f64) -> f64 {
        let mut v = 0.0;
        for w in self.at.windows(2) {
            let ((r0, h0), (r1, h1)) = (w[0], w[1]);
            let n = 20000; // exact pieces instead
            let _ = n;
            let dh = h1 - h0;
            let (lo, hi) = (r0.min(r1), r0.max(r1));
            if hi <= rho { v += PI * dh * (r0 * r0 + r0 * r1 + r1 * r1) / 3.0; }
            else if lo >= rho { v += PI * dh * rho * rho; }
            else {
                let f = (rho - lo) / (hi - lo);
                v += PI * dh * f * (lo * lo + lo * rho + rho * rho) / 3.0 + PI * dh * (1.0 - f) * rho * rho;
            }
        }
        v
    }
    fn full(&self) -> f64 { self.within(1.0e9) }
    fn chain(&self) -> PlanarChain<f64> {
        let at = &self.at;
        let mut p = start(p2(at[0].0, at[0].1)).line_to(p2(at[1].0, at[1].1), tol()).unwrap();
        for &(x, y) in &at[2..] { p = p.line_to(p2(x, y), tol()).unwrap(); }
        p.end(tol()).unwrap().chain
    }
    fn thread(&self, pose: &Pose, hand: f64, (from, to): (f64, f64)) -> Result<B, String> {
        let chain = self.chain();
        let s = ScrewSection::Around { outline: &chain, plane: pose.along(from), axis: axis() };
        screw_sweep(s, hand * self.climb, ScrewExtent::Length(to - from), tol()).map(|s| s.body).map_err(|e| format!("SWEEP {e}"))
    }
    fn r(&self, h: f64) -> f64 {
        let h0 = self.at[0].1;
        let x = h0 + (h - h0).rem_euclid(self.climb);
        for w in self.at.windows(2) {
            if w[0].1 <= x && x <= w[1].1 { return w[0].0 + (w[1].0 - w[0].0) * (x - w[0].1) / (w[1].1 - w[0].1); }
        }
        self.at[0].0
    }
}

fn mesh_volume(b: &B, by: f64) -> Result<f64, String> {
    let m = mesh::tessellate(b, by, tol()).map_err(|e| format!("MESH {e}"))?;
    let mut open: HashMap<(u32, u32), i64> = HashMap::new();
    let mut v = 0.0;
    let o = m.positions[0];
    for t in m.patches.iter().flat_map(|p| &p.triangles) {
        let [a, b, c] = t.map(|i| m.positions[i as usize] - o);
        v += a.dot(b.cross(c)) / 6.0;
        for (i, j) in [(0, 1), (1, 2), (2, 0)] { *open.entry((t[i], t[j])).or_default() += 1; *open.entry((t[j], t[i])).or_default() -= 1; }
    }
    if open.values().any(|n| *n != 0) { return Err("MESH OPEN".into()); }
    Ok(v)
}
fn short(e: impl core::fmt::Display) -> String { e.to_string().replace('\n', " ").chars().take(700).collect() }

/// The line of one body against its closed form.
fn verdict(b: &B, want: f64, solids: usize, full: bool) -> String {
    let mut bad = vec![];
    if b.solids().count() != solids { bad.push(format!("SOLIDS {} for {solids}", b.solids().count())); }
    if let Err(e) = topo::validate_geometric(b, tol()) { bad.push(format!("GEOM {e:?}").chars().take(200).collect()); }
    let mut s = String::new();
    match topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())) {
        Err(e) => s += &format!("unmeasured: {} ", short(e)),
        Ok(m) => match m.met() {
            Err(u) => s += &format!("unmet {} ", short(format!("{u:?}"))),
            Ok(m) => {
                let m = m.enclosure();
                let by = tol().eps() / 3.9 * m.surface_area;
                match m.volume {
                    None => s += "no volume ",
                    Some(v) => {
                        let (lo, hi) = v.pair();
                        if !(lo - by <= want && want <= hi + by) { bad.push(format!("VOLUME [{lo:e},{hi:e}] for {want:e}")); }
                        s += &format!("w={:.1e} d={:.1e} ", (hi - lo) / want, (0.5 * (hi + lo) - want) / want);
                    }
                }
            }
        },
    }
    if full {
        match mesh_volume(b, 1.0e-4) { Err(e) => bad.push(short(e)), Ok(v) => if (v - want).abs() > 0.05 * want { bad.push(format!("MESHVOL {v:e} for {want:e}")) } }
        let o = step_export::StepOptions { product_name: "p".into(), ..Default::default() };
        if let Err(e) = step_export::step_string(b, &o, tol()) { bad.push(format!("STEP {}", short(e))); }
    }
    if bad.is_empty() { format!("ok   {s}") } else { format!("BAD  {s}{}", bad.join(" ; ")) }
}
type R = Result<Option<B>, String>;
fn run(op: impl FnOnce() -> Result<BooleanResult<f64>, BooleanError>) -> R {
    match op() {
        Ok(BooleanResult::Body(b)) => Ok(Some(b.body)),
        Ok(BooleanResult::Empty) => Ok(None),
        Err(e) => Err(format!("refused {}", short(e))),
    }
}
fn say(name: &str, r: R, want: f64, solids: usize, full: bool) {
    let s = match r {
        Ok(Some(b)) => verdict(&b, want, solids, full),
        Ok(None) => if want < 1e-16 { "ok   empty".into() } else { format!("BAD  EMPTY for {want:e}") },
        Err(e) => e,
    };
    println!("@ {name} | {s}");
}
fn guard(name: &str, f: impl FnOnce()) {
    if let Err(e) = catch_unwind(AssertUnwindSafe(f)) {
        let m = e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        println!("@ {name} | PANIC {}", m.replace('\n', " ").chars().take(260).collect::<String>());
    }
}
fn var(n: &str, d: usize) -> usize { std::env::var(n).ok().and_then(|s| s.parse().ok()).unwrap_or(d) }

fn sizes() -> [(f64, f64); 6] { [(3.0e-3, 1.0e-3), (1.5e-3, 0.5e-3), (4.0e-3, 1.0e-3), (6.0e-3, 1.75e-3), (10.0e-3, 2.5e-3), (2.5e-3, 0.8e-3)] }

/// Claim 1 and 7: random threads and what is done to them.
#[test]
fn scenes() {
    let (from, n) = (var("FROM", 0), var("N", 40));
    (from..from + n).into_par_iter().for_each(|k| {
        let mut g = Rng(k as u64 * 7919 + 13);
        let far = g.of(&[0.0, 0.1, 1.0, 10.0]);
        let t0 = std::time::Instant::now();
        let pose = if k % 5 == 0 { Pose::upright() } else { Pose::random(&mut g, far) };
        let (c, p) = g.of(&sizes());
        let starts = g.of(&[1, 1, 1, 2, 3]);
        let hand = g.of(&[1.0, -1.0]);
        let sec = Sec::iso(c, p, g.n(), starts);
        let turns = if k % 23 == 11 { 20.0 } else { g.r(0.3, 4.0) };
        let len = turns * sec.climb;
        let root = sec.min();
        let id = format!("{k} R{c} p{p} s{starts} h{hand} t{turns:.3} far{far}");
        guard(&id, || {
            let t = match sec.thread(&pose, hand, (0.0, len)) { Ok(t) => t, Err(e) => { println!("@ {id} thread | {}", short(e)); return; } };
            let all = sec.full() * turns;
            say(&format!("{id} thread"), Ok(Some(t.clone())), all, 1, true);
            // shank of the crest's own radius, either end; head; both
            let more = 0.9 * c;
            for (nm, r) in [("crest", c), ("root", root), ("thin", 0.7 * root), ("wide", 1.3 * c), ("+2um", c + 2e-6), ("-2um", c - 2e-6), ("mid", 0.5 * (c + root))] {
                guard(&format!("{id} shank {nm}"), || {
                    let top = pose.bar(r, (len, len + more));
                    let s = run(|| topo::union(&t, &top, tol()));
                    if nm == "crest" {
                        if let Ok(Some(b)) = &s {
                            let head = pose.bar(1.6 * c, (len + more, len + 1.5 * more));
                            let h = run(|| topo::union(b, &head, tol()));
                            say(&format!("{id} bolt"), h, all + bar_v(r, more) + bar_v(1.6 * c, 0.5 * more), 1, true);
                            let foot = pose.bar(c, (-more, 0.0));
                            let h = run(|| topo::union(&foot, b, tol()));
                            say(&format!("{id} studs"), h, all + 2.0 * bar_v(r, more), 1, true);
                            // the joined bolt cut across its thread, and drilled
                            let cut = g_cut(k, len);
                            let over = pose.plate(3.0 * c, (-more, cut));
                            let h = run(|| topo::subtract(b, &over, tol()));
                            say(&format!("{id} bolt cut"), h, all * (1.0 - cut / len) + bar_v(r, more), 1, true);
                            let drill = pose.bar(0.4 * root, (-more, len + 2.0 * more));
                            let h = run(|| topo::subtract(b, &drill, tol()));
                            say(&format!("{id} bolt drilled"), h, all + bar_v(r, more) - bar_v(0.4 * root, len + more), 1, true);
                        }
                    }
                    say(&format!("{id} shank {nm}"), s, all + bar_v(r, more), 1, true);
                });
            }
            let m = 0.5 * sec.climb;
            let h = g_cut(k, len);
            guard(&format!("{id} cuts"), || {
                let over = pose.plate(3.0 * c, (h, len + m));
                say(&format!("{id} cut below"), run(|| topo::subtract(&t, &over, tol())), all * h / len, 1, true);
                say(&format!("{id} cut above"), run(|| topo::intersect(&over, &t, tol())), all * (1.0 - h / len), 1, true);
            });
            for share in [0.03, 0.5, 0.9] {
                guard(&format!("{id} radial {share}"), || {
                    let r = c - share * (c - root);
                    let bar = pose.bar(r, (-m, len + m));
                    let kept = sec.within(r) * turns;
                    say(&format!("{id} turned {share}"), run(|| topo::intersect(&t, &bar, tol())), kept, 1, true);
                    let bore = pose.bar(0.5 * root, (-m, len + m));
                    say(&format!("{id} bored"), run(|| topo::subtract(&t, &bore, tol())), all - bar_v(0.5 * root, len), 1, share == 0.5);
                });
            }
            guard(&format!("{id} tap"), || {
                let plate = pose.plate(3.0 * c, (0.3 * len, 0.7 * len));
                say(&format!("{id} tap"), run(|| topo::subtract(&plate, &t, tol())), 36.0 * c * c * 0.4 * len - 0.4 * all, 1, true);
                say(&format!("{id} bolt in plate"), run(|| topo::union(&plate, &t, tol())), 36.0 * c * c * 0.4 * len + 0.6 * all, 1, true);
                let die = pose.bar(1.5 * c, (0.3 * len, 0.7 * len));
                say(&format!("{id} die"), run(|| topo::subtract(&die, &t, tol())), bar_v(1.5 * c, 0.4 * len) - 0.4 * all, 1, true);
                // a washer clear of the thread, its planes at some height
                let hole = pose.bar(1.2 * c, (0.0, len));
                if let Ok(Some(w)) = run(|| topo::subtract(&plate, &hole, tol())) {
                    say(&format!("{id} washer"), run(|| topo::union(&w, &t, tol())), (36.0 * c * c - PI * 1.44 * c * c) * 0.4 * len + all, 2, false);
                }
            });
            guard(&format!("{id} along"), || {
                for (nm, r, a, b) in [("sleeve crest", c, 0.25 * len, 0.75 * len), ("sleeve root", root, 0.25 * len, 0.75 * len), ("crest past", c, 0.5 * len, 1.5 * len), ("root past", root, -0.5 * len, 1.5 * len)] {
                    let bar = pose.bar(r, (a, b));
                    let share = (b.min(len) - a.max(0.0)) / sec.climb;
                    let common = sec.within(r) * share;
                    say(&format!("{id} along {nm} U"), run(|| topo::union(&t, &bar, tol())), all + bar_v(r, b - a) - common, 1, true);
                    say(&format!("{id} along {nm} I"), run(|| topo::intersect(&t, &bar, tol())), common, 1, true);
                }
            });
        });
    });
}
fn g_cut(k: usize, len: f64) -> f64 { len * (0.13 + 0.74 * ((k as f64) * 0.618_033_988).fract()) }

/// Claim 3: points against analytic truth.
#[test]
fn points() {
    let band = Band::linear(tol()).unwrap();
    let eps = tol().eps();
    let (n, each) = (var("N", 12), var("EACH", 400));
    let tally = std::sync::Mutex::new(std::collections::BTreeMap::<String, [usize; 4]>::new());
    (0..n).into_par_iter().for_each(|k| {
        let mut g = Rng(k as u64 * 104729 + 5);
        let pose = if k % 3 == 0 { Pose::upright() } else { Pose::random(&mut g, 0.1) };
        let (c, p) = g.of(&sizes());
        let hand = g.of(&[1.0, -1.0]);
        let sec = Sec::iso(c, p, g.n(), 1);
        let turns = g.r(0.6, 5.0);
        let len = turns * p;
        let t = sec.thread(&pose, hand, (0.0, len)).unwrap();
        let root = sec.min();
        // signed "inside" functions by material predicate, with a margin of distance
        let thr = {
            let sec = sec.clone();
            move |r: f64, th: f64, h: f64| -> f64 {
                // signed distance-ish, negative inside (lower bound is not claimed): radial and axial
                let rad = r - sec.r(h - hand * p * th / TAU);
                rad.max(-h).max(h - len)
            }
        };
        type F = Box<dyn Fn(f64, f64, f64) -> f64 + Sync>;
        let mut bodies: Vec<(&str, B, F, Vec<f64>)> = vec![("thread", t.clone(), Box::new(thr.clone()), vec![c, root])];
        let m = 0.4 * p;
        // plate 3c square, tapped
        if let Ok(Some(b)) = run(|| topo::subtract(&pose.bar(1.5 * c, (m, len - m)), &t, tol())) {
            let f = thr.clone();
            bodies.push(("die", b, Box::new(move |r, th, h| (r - 1.5 * c).max(m - h).max(h - len + m).max(-f(r, th, h))), vec![c, root, 1.5 * c]));
        }
        // a stepped post with a bore, and a half turned cylinder
        let (r1, r2, r0) = (c, 0.6 * c, 0.3 * c);
        if let Ok(Some(b)) = run(|| topo::union(&pose.bar(r1, (0.0, c)), &pose.bar(r2, (c, 2.0 * c)), tol())) {
            if let Ok(Some(b)) = run(|| topo::subtract(&b, &pose.bar(r0, (0.5 * c, 3.0 * c)), tol())) {
                bodies.push(("post", b, Box::new(move |r, _, h| {
                    let outer = if h <= c { r - r1 } else { r - r2 };
                    let bore = if h >= 0.5 * c { r0 - r } else { -1.0 };
                    outer.max(bore).max(-h).max(h - 2.0 * c)
                }), vec![r1, r2, r0]));
            }
        }
        if let Ok(Some(b)) = run(|| topo::union(&t, &pose.bar(c, (len, len + c)), tol())) {
            let f = thr.clone();
            bodies.push(("bolt", b, Box::new(move |r, th, h| if h < len { f(r, th, h) } else { (r - c).max(h - len - c) }), vec![c, root]));
        }
        // a cylinder with a square window cut through one side: face with a hole/boundary
        {
            let q = pose.plate(0.4 * c, (0.3 * c, 0.9 * c));
            if let Ok(Some(b)) = run(|| topo::subtract(&pose.bar(c, (0.0, 1.5 * c)), &q, tol())) {
                bodies.push(("void", b, Box::new(move |r, th, h| {
                    let (x, y) = ((r * th.cos()).abs(), (r * th.sin()).abs());
                    let sq = (x.max(y) - 0.4 * c).max(0.3 * c - h).max(h - 0.9 * c);
                    (r - c).max(-h).max(h - 1.5 * c).max(-sq)
                }), vec![c]));
            }
        }
        for (nm, b, f, radii) in &bodies {
            let top = 2.2 * c.max(len);
            for _ in 0..each {
                let r = g.of(radii) + g.of(&[0.0, 0.3, 1.5, 3.0, 5.0, 8.0, 9.9, 10.1, 30.0]) * eps * g.of(&[1.0, -1.0]);
                let th = g.r(-PI, PI);
                let h = g.r(-0.3, 1.0) * top.min(if *nm == "thread" || *nm == "die" || *nm == "bolt" { len + c } else { 2.2 * c });
                // a truth that is settled 30 eps about
                let d = 40.0 * eps;
                let here = f(r, th, h) < 0.0;
                let q = pose.at(r, th, h);
                let got = topo::point_in_solid(b, q, band, tol());
                // whether near the boundary: sample the neighbourhood
                let near = [(d, 0., 0.), (-d, 0., 0.), (0., d, 0.), (0., -d, 0.), (0., 0., d), (0., 0., -d)].iter().any(|(a, t, z)| (f(r + a, th + t / r, h + z) < 0.0) != here);
                let mut tl = tally.lock().unwrap();
                let e = tl.entry(format!("{nm} {}", if near { "near" } else { "clear" })).or_default();
                match got {
                    Err(_) => { e[1] += 1; if !near { println!("@ {k} {nm} undecided, r {r:e} th {th} h {h:e} | {}", short(format!("{:?}", got.as_ref().err()))) } }
                    Ok(SolidContainment::OnBoundary) => { e[2] += 1; if !near { e[3] += 1; println!("@ {k} {nm} WRONG on for here={here} r {r:e} th {th} h {h:e}") } }
                    Ok(s) => {
                        let said = s == SolidContainment::In;
                        // near: wrong only if the truth a band away on both sides differs by more than the band
                        let far_wrong = said != here && f(r, th, h).abs() > 1.5 * eps && !near;
                        e[0] += 1;
                        if far_wrong || (near && said != here && f(r, th, h).abs() > 11.0 * eps) { e[3] += 1; println!("@ {k} {nm} WRONG {s:?} f={:e} r {r:e} th {th} h {h:e}", f(r, th, h)) }
                        if near && said != here && f(r, th, h).abs() > 1.2 * eps { println!("@ {k} {nm} NEARWRONG {s:?} f={:e} eps r {r:e} h {h:e}", f(r, th, h) / eps) }
                    }
                }
            }
        }
    });
    for (k, v) in tally.lock().unwrap().iter() { println!("# {k}: decided {} undecided {} on {} wrong {}", v[0], v[1], v[2], v[3]); }
}

/// Claim 2: which walls are cylinders.
#[test]
fn rounds() {
    let pose = Pose::upright();
    let kinds = |nm: &str, chain: &PlanarChain<f64>, ax: RevolveAxis<f64>, climb: f64, want: Option<f64>| {
        guard(nm, || {
            let s = ScrewSection::Around { outline: chain, plane: pose.along(0.0), axis: ax };
            match screw_sweep(s, climb, ScrewExtent::Turns(1.7), tol()) {
                Err(e) => println!("@ {nm} | refused {}", short(e)),
                Ok(s) => {
                    let w: Vec<String> = s.walls.iter().flatten().flatten().map(|&f| match s.body.face_surface(f).unwrap() { geom::Surface::Cylinder { radius, .. } => format!("C{:.9e}", radius.get()), _ => "fit".into() }).collect();
                    println!("@ {nm} | {w:?} {}", want.map_or(String::new(), |v| verdict(&s.body, v, 1, true)));
                }
            }
        });
    };
    let mk = |at: &[(f64, f64)]| { let mut p = start(p2(at[0].0, at[0].1)).line_to(p2(at[1].0, at[1].1), tol()).unwrap(); for &(x, y) in &at[2..] { p = p.line_to(p2(x, y), tol()).unwrap(); } p.end(tol()).unwrap().chain };
    let p = 1.0e-3; let (c, r) = (3.0e-3, 2.5e-3);
    let eps = tol().eps();
    let y = axis();
    for hand in [1.0, -1.0] {
        for lean in [0.0, 1e-18, 4.4e-19, 0.3 * eps, eps, 9.0 * eps, 20.0 * eps] {
            let at = vec![(c, 0.0), (c + lean, 0.2 * p), (r, 0.5 * p), (r, 0.8 * p), (c, p)];
            guard(&format!("lean {lean:e}"), || { let sec = Sec { at: at.clone(), climb: p }; kinds(&format!("lean {lean:e} h{hand}"), &mk(&at), y, hand * p, Some(1.7 * sec.full())); });
        }
        // crest and root that close on themselves from turn to turn
        for (nm, at) in [
            ("crest over the seam", vec![(c, 0.0), (c, 0.1 * p), (r, 0.4 * p), (r, 0.6 * p), (c, 0.9 * p), (c, p)]),
            ("root over the seam", vec![(r, 0.0), (r, 0.1 * p), (c, 0.4 * p), (c, 0.6 * p), (r, 0.9 * p), (r, p)]),
            ("plain bar of two sides", vec![(c, 0.0), (c, 0.5 * p), (c, p)]),
            ("square", vec![(c, 0.0), (c, 0.5 * p), (r, 0.5 * p), (r, p), (c, p)]),
            ("square small", vec![(c, 0.0), (c, 0.01 * p), (r, 0.01 * p), (r, p), (c, p)]),
        ] {
            guard(nm, || { let sec = Sec { at: at.clone(), climb: p }; kinds(&format!("{nm} h{hand}"), &mk(&at), y, hand * p, Some(1.7 * sec.full())); });
        }
        // moved and turned sketch frames
        for (ox, oy) in [(0.1, 0.0), (0.3, 0.7), (-1.7, 3.3)] {
            let at: Vec<_> = [(c, 0.0), (c, 0.125 * p), (r, 0.4 * p), (r, 0.7 * p), (c, p)].iter().map(|(a, b)| (a + ox, b + oy)).collect();
            let ax = RevolveAxis { origin: p2(ox, oy), dir: Vec2::new(0.0, 1.0) };
            guard("moved", || kinds(&format!("moved {ox} {oy}"), &mk(&at), ax, hand * p, None));
        }
        for (nm, a) in [("x", (1.0, 0.0)), ("-y", (0.0, -1.0)), ("3-4-5", (0.6, 0.8)), ("3-4 unnormed", (3.0, 4.0)), ("diag", (1.0, 1.0)), ("30deg", (0.5, 0.75f64.sqrt()))] {
            let n = (a.0 * a.0 + a.1 * a.1 as f64).sqrt(); let (dx, dy) = (a.0 / n, a.1 / n);
            let at: Vec<_> = [(c, 0.0), (c, 0.125 * p), (r, 0.4 * p), (r, 0.7 * p), (c, p)].iter().map(|&(q, h): &(f64, f64)| (q * dy + h * dx, -q * dx + h * dy)).collect();
            let ax = RevolveAxis { origin: p2(0.0, 0.0), dir: Vec2::new(a.0, a.1) };
            guard("turned", || kinds(&format!("turned {nm} h{hand}"), &mk(&at), ax, hand * p, None));
        }
    }
}

/// Claim 6: a face near a vertex of the edge; and one clear of the thread at that height.
#[test]
fn vertices() {
    let eps = tol().eps();
    let c = 3.0e-3; let p = 1.0e-3;
    let sec = Sec::iso(c, p, 0.1, 1);
    for hand in [1.0, -1.0] {
        let mut g = Rng(99);
        let pose = if hand > 0.0 { Pose::upright() } else { Pose::random(&mut g, 0.1) };
        let t = sec.thread(&pose, hand, (0.0, 3.0 * p)).unwrap();
        let all = sec.full();
        for v in [0.451_213_7, 1.451_213_7] {
            for off in [0.0, 0.01, 0.03, 0.06, 0.1, 0.5, 1.0, 2.0, 5.0, 9.0, 10.0, 10.3, 10.6, 12.0, 15.0] {
                for side in [1.0, -1.0] {
                    let h = v * p + side * off * eps;
                    let id = format!("v{v} {} eps h{hand}", side * off);
                    guard(&id, || {
                        let over = pose.plate(3.0 * c, (h, 4.0 * p));
                        let r = run(|| topo::subtract(&t, &over, tol()));
                        let refused = r.is_err();
                        say(&format!("{id} cut"), r, all * h / p, 1, false);
                        if refused {
                            for s in [1.0, -1.0] {
                                let h2 = h + s * 3.0 * 10.5 * eps;
                                let over = pose.plate(3.0 * c, (h2, 4.0 * p));
                                say(&format!("{id} moved {s}"), run(|| topo::subtract(&t, &over, tol())), all * h2 / p, 1, false);
                            }
                        }
                        // a tool's end
                        let tool = pose.bar(0.5 * (c + sec.min()), (h, 4.0 * p));
                        say(&format!("{id} bore end"), run(|| topo::subtract(&t, &tool, tol())), 3.0 * all - (3.0 - h / p) * sec.within(0.5 * (c + sec.min())), 1, false);
                        // blind bore well inside the root: no edge of the thread is near its end
                        let tool = pose.bar(0.5 * sec.min(), (h, 4.0 * p));
                        say(&format!("{id} blind bore"), run(|| topo::subtract(&t, &tool, tol())), 3.0 * all - bar_v(0.5 * sec.min(), 3.0 * p - h), 1, false);
                        // a washer clear of the thread
                        let plate = pose.plate(3.0 * c, (h, h + 0.7 * p));
                        if let Ok(Some(w)) = run(|| topo::subtract(&plate, &pose.bar(1.2 * c, (0.0, 4.0 * p)), tol())) {
                            say(&format!("{id} washer"), run(|| topo::union(&w, &t, tol())), (36.0 - PI * 1.44) * c * c * 0.7 * p + 3.0 * all, 2, false);
                        }
                    });
                }
            }
        }
    }
}

/// Springs: a closed section beside the axis.
#[test]
fn springs() {
    let n = var("N", 24);
    (0..n).into_par_iter().for_each(|k| {
        let mut g = Rng(k as u64 * 31 + 7);
        let pose = if k % 4 == 0 { Pose::upright() } else { Pose::random(&mut g, 0.3) };
        let (a, b) = (4.5e-3, 5.5e-3);
        let hh = 0.5e-3;
        let climb = g.of(&[1.0, -1.0]) * g.r(1.4e-3, 3.0e-3);
        let turns = if k % 6 == 0 { 12.0 } else { g.r(0.4, 4.0) };
        let wire = pose.poly(&[(a, -hh), (b, -hh), (b, hh), (a, hh)], pose.along(0.0));
        let id = format!("spring {k} c{climb:.2e} t{turns:.2}");
        guard(&id, || {
            let s = match screw_sweep(ScrewSection::Beside { profile: &wire, axis: axis() }, climb, ScrewExtent::Turns(turns), tol()) { Ok(s) => s.body, Err(e) => { println!("@ {id} | refused {}", short(e)); return; } };
            let all = turns * PI * (b * b - a * a) * 2.0 * hh;
            say(&format!("{id} whole"), Ok(Some(s.clone())), all, 1, true);
            let len = turns * climb.abs();
            // a core inside, clear; a core of the inner radius; a sleeve of the outer
            for (nm, r) in [("clear", a - 1e-4), ("core 2um under", a - 2e-6), ("mid", 0.5 * (a + b))] {
                let core = pose.bar(r, (-2e-3, len + 2e-3));
                let inside = if r > a { turns * PI * (r * r - a * a) * 2.0 * hh } else { 0.0 };
                // the slots cut by the ends' planes: whole spring lies over 0..len
                let kept = if r > a { f64::NAN } else { 0.0 };
                let u = run(|| topo::union(&s, &core, tol()));
                if r < a { say(&format!("{id} {nm} U"), u, all + bar_v(r, len + 4e-3), 2, false); }
                else { say(&format!("{id} {nm} U"), u, all + bar_v(r, len + 4e-3) - inside, 1, true); say(&format!("{id} {nm} I"), run(|| topo::intersect(&s, &core, tol())), inside, 1, true); }
            }
            let core = pose.bar(a, (-2e-3, len + 2e-3));
            say(&format!("{id} core exact U"), run(|| topo::union(&s, &core, tol())), all + bar_v(a, len + 4e-3), 1, true);
            let core = pose.bar(b, (-2e-3, len + 2e-3));
            say(&format!("{id} sleeve exact I"), run(|| topo::intersect(&s, &core, tol())), all, 1, true);
            say(&format!("{id} sleeve exact D"), run(|| topo::subtract(&core, &s, tol())), bar_v(b, len + 4e-3) - all, 1, true);
        });
    });
}

/// Claim 5: the bound's own expression (ported from `carrier_metric_length`) against walked lengths.
#[test]
fn lengths() {
    use geom_core::{Bounds, Interval, Real, SpanLocate};
    fn bound<T: Real + SpanLocate>(c: &geom::NurbsCurve3<T>, t0: T, t1: T, d: impl Fn(Point3<T>, Point3<T>) -> f64) -> f64 {
        let knots = c.knot_values();
        let met = (knots.locate(t0)).zip(knots.locate(t1));
        let controls = met.map_or(c.control(), |(a, b)| {
            let first = a.0.span().index().min(b.0.span().index());
            let last = a.1.span().index().max(b.1.span().index());
            &c.control()[first - knots.degree()..=last]
        });
        controls.windows(2).map(|w| d(w[0], w[1])).sum()
    }
    let mut g = Rng(4242);
    let (mut worst, mut n, mut tight, mut past) = (0.0f64, 0, 0.0f64, 0.0f64);
    for k in 0..var("EACH", 4000) {
        let p = 1 + (g.n() * 4.0) as usize;
        let spans = 1 + (g.n() * 8.0) as usize;
        let mut inner = vec![];
        for i in 1..spans { let m = 1 + (g.n() * p as f64) as usize; let x = i as f64 + g.r(-0.4, 0.4); for _ in 0..if g.n() < 0.4 { m } else { 1 } { inner.push(x); } }
        let breaks: Vec<f64> = { let mut b = inner.clone(); b.dedup(); b };
        let mut kn = vec![0.0; p + 1]; kn.extend(&inner); kn.extend(vec![spans as f64; p + 1]);
        let Ok(kv) = geom_core::spline::KnotVector::clamped(kn, p) else { continue };
        let m = kv.control_count();
        let ctl: Vec<_> = (0..m).map(|_| Point3::new(g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0))).collect();
        let w: Vec<f64> = (0..m).map(|_| if k % 3 == 0 { 1.0 } else if k % 3 == 1 { g.r(0.2, 5.0) } else { 10f64.powf(g.r(-3.0, 3.0)) }).collect();
        let c = geom::NurbsCurve3::new(kv, ctl, w).unwrap();
        let mut ends: Vec<f64> = breaks.clone(); ends.extend([0.0, spans as f64]);
        for _ in 0..4 { ends.push(g.r(0.0, spans as f64)); }
        for &x in &breaks { ends.push(x.next_up()); ends.push(x.next_down()); }
        for _ in 0..6 {
            let (a, b) = (g.of(&ends), g.of(&ends));
            let steps = 3000;
            let walked: f64 = (0..steps).map(|i| { let t = |i: usize| a + (b - a) * i as f64 / steps as f64; c.eval(t(i)).distance(c.eval(t(i + 1))) }).sum();
            let d = |x: Point3<f64>, y: Point3<f64>| x.distance(y);
            let l = bound(&c, a, b, d);
            n += 1;
            if walked > l * (1.0 + 1e-12) + 1e-13 { worst = worst.max(walked - l); println!("@ SHORT k{k} p{p} [{a},{b}] walked {walked} bound {l} breaks {breaks:?}"); }
            if l > 0.0 { tight = tight.max(walked / l); }
            // interval ends wider than a point
            let wide = |x: f64| Interval::from_bounds((x - 0.3).max(0.0), (x + 0.3).min(spans as f64));
            let at = <Interval as Real>::from_f64;
            let ci = geom::Curve3::Nurbs(std::sync::Arc::new(c.clone())).fixture_at(geom_core::lift::Stated(at));
            if let geom::Curve3::Nurbs(ci) = &ci {
                let li = bound(ci, wide(a), wide(b), |x, y| { let e = x.distance(y).ends().unwrap(); e.hi() });
                if li + 1e-12 < l { println!("@ INTERVAL BOUND UNDER THE POINT'S k{k} {li} {l}"); }
            }
            // past the knots
            let (a, b) = (spans as f64 - 0.1, spans as f64 + 0.2);
            let walked: f64 = (0..steps).map(|i| { let t = |i: usize| a + (b - a) * i as f64 / steps as f64; c.eval(t(i)).distance(c.eval(t(i + 1))) }).sum();
            past = past.max(walked / bound(&c, a, b, d));
        }
    }
    println!("# lengths: {n} stretches, worst short {worst:e}, most walked/bound {tight}, past the knots walked/bound {past}");
}

/// Claim 4: the stored column against an exact helix of my own, beside the envelope-free volume brackets.
#[test]
fn pads() {
    for (k, &(c, p)) in sizes().iter().enumerate() {
        for turns in [0.6, 3.0, 20.0] {
            let mut g = Rng(k as u64 + 77);
            let pose = if k % 2 == 0 { Pose::upright() } else { Pose::random(&mut g, 1.0) };
            let hand = if k % 2 == 0 { 1.0 } else { -1.0 };
            let sec = Sec::iso(c, p, 0.0, 1);
            let t = sec.thread(&pose, hand, (0.0, turns * p)).unwrap();
            let mut most = 0.0f64;
            for e in t.edge_views() {
                let Some(cv) = e.certified() else { continue };
                let geom::Curve3::Nurbs(n) = cv.carrier() else { continue };
                let (a, b) = cv.params();
                let (pa, pb) = (n.eval(a), n.eval(b));
                let up = |q: Point3<f64>| (q - pose.o).dot(pose.w);
                if (up(pa) - up(pb)).abs() < 1e-9 { continue; }
                let rad = |q: Point3<f64>| { let d = q - pose.o; (d - pose.w * d.dot(pose.w)).norm() };
                let r = if (rad(pa) - c).abs() < 1e-7 { c } else { sec.min() };
                // the exact helix in height: angle fixed by the section's corner heights
                for i in 0..=400 {
                    let s = a + (b - a) * i as f64 / 400.0;
                    let q = n.eval(s);
                    let (h, d) = (up(q), q - pose.o);
                    let th = d.dot(pose.v).atan2(d.dot(pose.u));
                    // corner heights at this radius; nearest turn
                    let off = sec.at.iter().filter(|x| (x.0 - r).abs() < 1e-12).map(|x| { let w = h - hand * p * th / TAU - x.1; let w = (w / p - (w / p).round()) * p; (w * r / r.hypot(p / TAU)).hypot(rad(q) - r) }).fold(9.0, f64::min);
                    most = most.max(off);
                }
            }
            let m = topo::mass_properties(&t, tol(), topo::test_support::pinned_resolution(tol())).unwrap().met().unwrap().enclosure();
            let (lo, hi) = m.volume.unwrap().pair();
            let want = turns * sec.full();
            let helix_area: f64 = { // crest and root exact
                let flat = |r: f64, h: f64| TAU * r * h * turns; flat(c, 0.125 * p) + flat(sec.min(), 0.25 * p) };
            println!("# pads R{c} p{p} t{turns}: edge off its helix {:.2e} eps; V [{:.2e}, {:.2e}] about want, holds {}; area {:e} (flats {helix_area:e}) pad/area {:.3} eps", most / tol().eps(), (lo - want) / want, (hi - want) / want, lo - tol().eps() / 3.9 * m.surface_area <= want && want <= hi + tol().eps() / 3.9 * m.surface_area, m.surface_area, (hi - lo) / m.surface_area / tol().eps());
        }
    }
}

/// Claim 2: a crest that runs smoothly into an arc, and one whose outline closes within the tolerance only.
#[test]
fn joints() {
    let p = 1.0e-3; let (c, r) = (3.0e-3, 2.5e-3); let eps = tol().eps();
    for hand in [1.0, -1.0] {
        for (pn, pose) in [("up", Pose::upright()), ("lean", Pose::random(&mut Rng(3), 0.2))] {
            for turns in [0.5, 1.7, 6.0] {
                let id = format!("smooth arc {pn} h{hand} t{turns}");
                guard(&id, || {
                    let rho = 0.1 * p; let s = 0.5f64.sqrt();
                    let chain = start(p2(c, 0.0)).line_to(p2(c, 0.2 * p), tol()).unwrap()
                        .tangent().arc_to(profile::End { p: p2(c - rho, 0.2 * p + rho) }, tol()).unwrap()
                        .line_to(p2(r, 0.6 * p), tol()).unwrap().line_to(p2(r, 0.8 * p), tol()).unwrap().line_to(p2(c, p), tol()).unwrap().end(tol()).unwrap().chain;
                    let cone = |a: f64, b: f64, h: f64| PI * h * (a * a + a * b + b * b) / 3.0;
                    // arc: r(x) = c-rho + sqrt(rho^2-x^2), x in 0..rho
                    let m = c - rho;
                    let arc = PI * (m * m * rho + 2.0 * m * PI * rho * rho / 4.0 + 2.0 * rho.powi(3) / 3.0);
                    let want = turns * (PI * c * c * 0.2 * p + arc + cone(c - rho, r, 0.3 * p) + PI * r * r * 0.2 * p + cone(r, c, 0.2 * p));
                    let sec = ScrewSection::Around { outline: &chain, plane: pose.along(0.0), axis: axis() };
                    match screw_sweep(sec, hand * p, ScrewExtent::Turns(turns), tol()) {
                        Err(e) => println!("@ {id} | refused {}", short(e)),
                        Ok(t) => {
                            say(&id, Ok(Some(t.body.clone())), want, 1, true);
                            let len = turns * p;
                            let shank = pose.bar(c, (len, len + c));
                            say(&format!("{id} shank"), run(|| topo::union(&t.body, &shank, tol())), want + bar_v(c, c), 1, true);
                            let over = pose.plate(3.0 * c, (0.37 * len, 2.0 * len));
                            say(&format!("{id} cut"), run(|| topo::subtract(&t.body, &over, tol())), 0.37 * want, 1, true);
                        }
                    }
                });
                for d in [0.3, 0.9, -0.9, 3.0] {
                    for (nm, at) in [
                        ("last", vec![(c, 0.0), (r, 0.3 * p), (r, 0.6 * p), (c + d * eps, 0.9 * p), (c + d * eps, p)]),
                        ("first", vec![(c + d * eps, 0.0), (c + d * eps, 0.1 * p), (r, 0.3 * p), (r, 0.6 * p), (c, p)]),
                        ("height", vec![(c, 0.0), (c, 0.1 * p), (r, 0.3 * p), (r, 0.6 * p), (c, p + d * eps)]),
                    ] {
                        let id = format!("closes {nm} {d} {pn} h{hand} t{turns}");
                        guard(&id, || {
                            let sec = Sec { at, climb: p };
                            match sec.thread(&pose, hand, (0.0, turns * p)) {
                                Err(e) => println!("@ {id} | {}", short(e)),
                                Ok(t) => {
                                    say(&id, Ok(Some(t.clone())), turns * sec.full(), 1, true);
                                    let (len, r) = (turns * p, c + d * eps);
                                    for rad in [c, r] {
                                        let shank = pose.bar(rad, (len, len + c));
                                        say(&format!("{id} shank {rad:e}"), run(|| topo::union(&t, &shank, tol())), turns * sec.full() + bar_v(rad, c), 1, true);
                                    }
                                }
                            }
                        });
                    }
                }
            }
        }
    }
}

/// Claim 2: two sides along the axis parted by a tiny step.
#[test]
fn steps() {
    let p = 1.0e-3; let (c, r) = (3.0e-3, 2.5e-3); let eps = tol().eps();
    for step in [12.0 * eps, 50.0 * eps, 1e-6, 1e-5, 5e-5] {
        for hand in [1.0, -1.0] {
            let id = format!("step {step:.2e} h{hand}");
            guard(&id, || {
                let at = vec![(c, 0.0), (c, 0.2 * p), (c - step, 0.2 * p), (c - step, 0.4 * p), (r, 0.6 * p), (r, 0.8 * p), (c, p)];
                let sec = Sec { at, climb: p };
                let t0 = std::time::Instant::now();
                let t = match sec.thread(&Pose::upright(), hand, (0.0, 1.7 * p)) { Err(e) => { println!("@ {id} | {} {:?}", short(e), t0.elapsed()); return; } Ok(t) => t };
                println!("# {id} swept {:?}", t0.elapsed());
                let v = verdict(&t, 1.7 * sec.full(), 1, false);
                println!("@ {id} | {v} {:?}", t0.elapsed());
                let over = Pose::upright().plate(3.0 * c, (0.7 * p, 3.0 * p));
                say(&format!("{id} cut"), run(|| topo::subtract(&t, &over, tol())), 0.7 * sec.full(), 1, false);
                println!("# {id} cut {:?}", t0.elapsed());
                let v = mesh_volume(&t, 2e-5);
                println!("# {id} meshed {v:?} {:?}", t0.elapsed());
            });
        }
    }
}

/// Claim 1: which threads a shank of the crest's radius joins, and which end.
#[test]
fn starts() {
    let (c, p) = (3.0e-3, 1.0e-3);
    let root = Sec::iso(c, p, 0.0, 1).min();
    for (pn, pose) in [("up", Pose::upright()), ("lean", Pose::random(&mut Rng(3), 0.2))] {
        for hand in [1.0, -1.0] {
            for starts in [1usize, 2, 3, 4] {
                for turns in [0.6, 2.3] {
                    let sec = Sec::iso(c, p, 0.1, starts);
                    let len = turns * sec.climb; let all = turns * sec.full();
                    let id = format!("s{starts} t{turns} {pn} h{hand}");
                    guard(&id, || {
                        let t = sec.thread(&pose, hand, (0.0, len)).unwrap();
                        for (nm, r) in [("crest", c), ("root", root), ("crest+2um", c + 2e-6)] {
                            let (top, foot) = (pose.bar(r, (len, len + c)), pose.bar(r, (-c, 0.0)));
                            say(&format!("{id} {nm} top"), run(|| topo::union(&t, &top, tol())), all + bar_v(r, c), 1, false);
                            say(&format!("{id} {nm} foot"), run(|| topo::union(&foot, &t, tol())), all + bar_v(r, c), 1, false);
                            if let Ok(Some(b)) = run(|| topo::union(&t, &top, tol())) {
                                say(&format!("{id} {nm} both"), run(|| topo::union(&b, &foot, tol())), all + 2.0 * bar_v(r, c), 1, false);
                            }
                        }
                    });
                }
            }
        }
    }
}

/// The order of the operands, either end, one start; and a spring's outer side.
#[test]
fn order() {
    let (c, p) = (3.0e-3, 1.0e-3);
    let sec = Sec::iso(c, p, 0.1, 1);
    let root = sec.min();
    for (pn, pose) in [("up", Pose::upright()), ("lean", Pose::random(&mut Rng(3), 0.2))] {
        for hand in [1.0, -1.0] {
            let len = 2.3 * p; let all = 2.3 * sec.full();
            let t = sec.thread(&pose, hand, (0.0, len)).unwrap();
            for (nm, r) in [("crest", c), ("root", root)] {
                let (top, foot) = (pose.bar(r, (len, len + c)), pose.bar(r, (-c, 0.0)));
                for (e, bar) in [("top", &top), ("foot", &foot)] {
                    say(&format!("{pn} h{hand} {nm} {e} thread first"), run(|| topo::union(&t, bar, tol())), all + bar_v(r, c), 1, false);
                    say(&format!("{pn} h{hand} {nm} {e} shank first"), run(|| topo::union(bar, &t, tol())), all + bar_v(r, c), 1, false);
                }
            }
        }
    }
}

/// The ordinary bolt: joined, meshed and written as STEP, and the same bolt with its head and shank first.
#[test]
fn bolt() {
    for (d, p) in [(3.0, 0.5), (6.0, 1.0), (8.0, 1.0), (12.0, 1.75)] {
        for (pn, pose) in [("up", Pose::upright()), ("lean", Pose::random(&mut Rng(8), 0.1))] {
            for hand in [1.0, -1.0] {
                let (c, p) = (0.5e-3 * d, 1e-3 * p);
                let id = format!("M{d} {pn} h{hand}");
                guard(&id, || {
                    let sec = Sec::iso(c, p, 0.1, 1);
                    let (turns, l) = (3.0, 3.0 * p);
                    let t = sec.thread(&pose, hand, (0.0, l)).unwrap();
                    let shank = pose.bar(c, (l, l + c));
                    let head = pose.bar(1.6 * c, (l + c, l + 1.5 * c));
                    let want = turns * sec.full() + bar_v(c, c) + bar_v(1.6 * c, 0.5 * c);
                    match run(|| topo::union(&t, &shank, tol())) {
                        Ok(Some(b)) => {
                            let whole = run(|| topo::union(&b, &head, tol()));
                            if let Ok(Some(w)) = &whole {
                                let step = step_export::step_string(w, &step_export::StepOptions::default(), tol());
                                match step {
                                    Ok(s) => println!("# {id} step {} bytes, cylinders {}, splines {}", s.len(), s.matches("CYLINDRICAL_SURFACE").count(), s.matches("B_SPLINE_SURFACE_WITH_KNOTS").count()),
                                    Err(e) => println!("@ {id} step | BAD {}", short(e)),
                                }
                                let v = mesh_volume(w, 1e-4);
                                println!("# {id} mesh {v:?} for {want:e}");
                            }
                            say(&format!("{id} thread, shank, head"), whole, want, 1, false);
                        }
                        Ok(None) => println!("@ {id} | BAD empty"),
                        Err(e) => println!("@ {id} thread + shank | refused {}", short(e)),
                    }
                    if let Ok(Some(b)) = run(|| topo::union(&head, &shank, tol())) {
                        say(&format!("{id} (head, shank), thread"), run(|| topo::union(&b, &t, tol())), want, 1, false);
                        say(&format!("{id} thread, (head, shank)"), run(|| topo::union(&t, &b, tol())), want, 1, false);
                    }
                });
            }
        }
    }
}

#[path = "mend_probe.rs"]
mod mend;
