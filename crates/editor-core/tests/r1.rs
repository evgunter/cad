//! Review probe: parts with arcs at lattice and random poses against a
//! signed-distance reference of the probe's own.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code, unreachable_pub, clippy::indexing_slicing)]
mod corpus { use editor_core::*; pub fn body_of(_: &Evaluation<f64>, _: RecipeNodeId) -> topo::Body<f64> { unimplemented!() } }
#[path = "fixture/mod.rs"]
mod fixture;
use editor_core::*;
use fixture::{insert, len, len2, scl};
use geom_core::{RigidMotion, Tol};
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Debug)]
struct Lp { v: Vec<[f64; 2]>, b: Vec<f64>, c: Vec<([f64; 2], f64)> } // bulge per edge; corners with fillets, where any
#[derive(Clone, Debug)]
struct Shape { outer: Option<Lp>, disc: Option<([f64; 2], f64)>, holes: Vec<([f64; 2], f64)>, rholes: Vec<Lp> }
#[derive(Clone, Debug)]
struct Solid { s: Shape, h: f64, r: [[f64; 3]; 3], t: [f64; 3] }

struct Rng(u64);
impl Rng {
    fn n(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) }
    fn b(&mut self, k: usize) -> usize { (self.n() % k as u64) as usize }
    fn u(&mut self) -> f64 { (self.n() >> 11) as f64 / (1u64 << 53) as f64 }
}

fn arc_of(p: [f64; 2], q: [f64; 2], b: f64) -> ([f64; 2], f64) {
    let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
    let k = (1.0 - b * b) / (4.0 * b);
    let c = [(p[0] + q[0]) / 2.0 - dy * k, (p[1] + q[1]) / 2.0 + dx * k];
    (c, (c[0] - p[0]).hypot(c[1] - p[1]))
}
fn seg_side(p: [f64; 2], q: [f64; 2], x: [f64; 2]) -> f64 { (q[0] - p[0]) * (x[1] - p[1]) - (q[1] - p[1]) * (x[0] - p[0]) }
impl Lp {
    fn dist(&self, x: [f64; 2]) -> f64 {
        let n = self.v.len();
        let mut d = f64::INFINITY;
        for i in 0..n {
            let (p, q, b) = (self.v[i], self.v[(i + 1) % n], self.b[i]);
            let ends = (x[0] - p[0]).hypot(x[1] - p[1]).min((x[0] - q[0]).hypot(x[1] - q[1]));
            d = d.min(ends);
            if b == 0.0 {
                let l2 = (q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2);
                let t = ((x[0] - p[0]) * (q[0] - p[0]) + (x[1] - p[1]) * (q[1] - p[1])) / l2;
                if t > 0.0 && t < 1.0 { d = d.min(seg_side(p, q, x).abs() / l2.sqrt()); }
            } else {
                let (c, r) = arc_of(p, q, b);
                let l = (x[0] - c[0]).hypot(x[1] - c[1]);
                if l > 1e-12 {
                    let f = [c[0] + (x[0] - c[0]) * r / l, c[1] + (x[1] - c[1]) * r / l];
                    // ccw arc (b>0) lies right of the chord
                    if seg_side(p, q, f) * b.signum() <= 0.0 { d = d.min((l - r).abs()); }
                } else { d = d.min(r); }
            }
        }
        d
    }
    fn inside(&self, x: [f64; 2]) -> bool {
        let n = self.v.len();
        let mut odd = false;
        for i in 0..n {
            let (p, q, b) = (self.v[i], self.v[(i + 1) % n], self.b[i]);
            if (p[1] > x[1]) != (q[1] > x[1]) && x[0] < p[0] + (x[1] - p[1]) * (q[0] - p[0]) / (q[1] - p[1]) { odd = !odd; }
            if b != 0.0 {
                let (c, r) = arc_of(p, q, b);
                if (x[0] - c[0]).hypot(x[1] - c[1]) < r && b.abs() <= 1.0 && seg_side(p, q, x) * b.signum() < 0.0 { odd = !odd; }
            }
        }
        odd
    }
    fn sd(&self, x: [f64; 2]) -> f64 {
        let d = self.dist(x);
        let j = (d * 0.3).min(1e-9);
        if self.inside([x[0] + j * 0.7123, x[1] + j * 0.4517]) { d } else { -d }
    }
    fn shift(mut self, by: [f64; 2]) -> Self { for v in self.v.iter_mut().chain(self.c.iter_mut().map(|c| &mut c.0)) { v[0] += by[0]; v[1] += by[1]; } self }
}
impl Shape {
    fn sd(&self, x: [f64; 2]) -> f64 {
        let mut d = match (&self.outer, &self.disc) { (Some(l), _) => l.sd(x), (_, Some((c, r))) => r - (x[0] - c[0]).hypot(x[1] - c[1]), _ => unreachable!() };
        for (c, r) in &self.holes { d = d.min((x[0] - c[0]).hypot(x[1] - c[1]) - r); }
        for l in &self.rholes { d = d.min(-l.sd(x)); }
        d
    }
    fn arcs(&self) -> bool { self.disc.is_some() || !self.holes.is_empty() || self.outer.iter().chain(&self.rholes).any(|l| l.b.iter().any(|&b| b != 0.0)) }
}
impl Solid {
    fn put(&self, p: [f64; 3]) -> [f64; 3] { core::array::from_fn(|i| self.t[i] + (0..3).map(|k| self.r[i][k] * p[k]).sum::<f64>()) }
    fn sd(&self, p: [f64; 3]) -> f64 {
        let d = [p[0] - self.t[0], p[1] - self.t[1], p[2] - self.t[2]];
        let l: [f64; 3] = core::array::from_fn(|k| (0..3).map(|i| self.r[i][k] * d[i]).sum());
        l[2].min(self.h - l[2]).min(self.s.sd([l[0], l[1]]))
    }
    fn local_box(&self) -> [[f64; 2]; 2] {
        match (&self.s.outer, &self.s.disc) {
            (Some(l), _) => { let mut b = [[f64::INFINITY, f64::NEG_INFINITY]; 2]; for v in &l.v { for k in 0..2 { b[k][0] = b[k][0].min(v[k] - 0.6); b[k][1] = b[k][1].max(v[k] + 0.6); } } b }
            (_, Some((c, r))) => [[c[0] - r, c[0] + r], [c[1] - r, c[1] + r]],
            _ => unreachable!(),
        }
    }
}
/// max over p of min(sdA, sdB), and where.
fn pen(a: &Solid, b: &Solid, rng: &mut Rng) -> (f64, [f64; 3]) {
    let f = |p: [f64; 3]| a.sd(p).min(b.sd(p));
    let bx = a.local_box();
    let mut starts = Vec::new();
    for i in 0..2400 {
        let (s, bx) = if i % 2 == 0 { (a, bx) } else { (b, b.local_box()) };
        let l = [bx[0][0] + rng.u() * (bx[0][1] - bx[0][0]), bx[1][0] + rng.u() * (bx[1][1] - bx[1][0]), s.h * match rng.b(6) { 0 => 0.0, 1 => 1.0, _ => rng.u() }];
        let p = s.put(l);
        starts.push((f(p), p));
    }
    starts.sort_by(|x, y| y.0.total_cmp(&x.0));
    let mut best = starts[0];
    for s in starts.iter().take(10) {
        let (mut v, mut p) = *s;
        let mut h = 0.1;
        let mut fails = 0;
        while h > 1e-9 {
            let q = core::array::from_fn(|k| p[k] + h * (rng.u() + rng.u() + rng.u() - 1.5) * if rng.b(3) == 0 { 0.02 } else { 1.0 });
            let w = f(q);
            if w > v { v = w; p = q; fails = 0; h *= 1.3; } else { fails += 1; if fails > 14 { h *= 0.6; fails = 0; } }
        }
        if v > best.0 { best = (v, p); }
        if best.0 > 1e-3 { break; }
    }
    best
}

const Q: f64 = 0.41421356237309503; // tan(pi/8), quarter arc
fn rect(w: f64, h: f64, round: [f64; 4]) -> Lp {
    let c = [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]];
    let mut round = round; round[0] = 0.0; round[3] = round[3].min(0.0); if round[1] > 0.0 && round[2] > 0.0 { round[2] = 0.0; }
    let mut l = Lp { v: vec![], b: vec![], c: (0..4).map(|i| (c[i], round[i])).collect() };
    for i in 0..4 {
        if round[i] == 0.0 { l.v.push(c[i]); l.b.push(0.0); continue; }
        let (p, n) = (c[(i + 3) % 4], c[(i + 1) % 4]);
        let to = |q: [f64; 2]| { let d = [q[0] - c[i][0], q[1] - c[i][1]]; let k = round[i].abs() / d[0].hypot(d[1]); [c[i][0] + d[0] * k, c[i][1] + d[1] * k] };
        l.v.push(to(p)); l.b.push(if round[i] > 0.0 { Q } else { -Q }); // negative: a bite at the corner
        l.v.push(to(n)); l.b.push(0.0);
    }
    l
}
fn shape(r: &mut Rng) -> Shape {
    let dim = |r: &mut Rng| [0.75, 1.0, 1.25, 1.5, 2.0][r.b(5)];
    let mut s = Shape { outer: None, disc: None, holes: vec![], rholes: vec![] };
    match r.b(9) {
        0 | 1 => { let (w, h) = (dim(r), dim(r)); let q = core::array::from_fn(|_| [0.0, 0.0, 0.25, -0.25][r.b(4)]); s.outer = Some(rect(w, h, q)); }
        2 | 3 => { let (w, h) = (dim(r), dim(r)); s.outer = Some(rect(w, h, [0.0; 4])); let c = [w / 2.0, h / 2.0]; let m = w.min(h) / 2.0; let q = [0.125, 0.25, 0.5][r.b(3)]; s.holes.push((c, if q < m { q } else { 0.25 })); }
        4 => { let w = 1.0; s.outer = Some(Lp { v: vec![[0.0, 0.0], [w, 0.0]], b: vec![0.0, 1.0], c: vec![] }); }
        5 => { let q = [0.25, 0.5][r.b(2)]; s.disc = Some(([0.5, 0.5], q)); }
        6 => { // a side with an arc out or in
            let (w, h) = (1.5, dim(r)); let b = [1.0, -1.0, 0.5, -0.5][r.b(4)];
            s.outer = Some(Lp { v: vec![[0.0, 0.0], [0.5, 0.0], [1.0, 0.0], [w, 0.0], [w, h], [0.0, h]], b: vec![0.0, b, 0.0, 0.0, 0.0, 0.0], c: vec![] }); }
        7 => { // an L, its reflex corner perhaps filleted
            let f = r.b(2) == 0;
            s.outer = Some(if f { Lp { v: vec![[0.0, 0.0], [2.0, 0.0], [2.0, 0.75], [1.0, 0.75], [0.75, 1.0], [0.75, 2.0], [0.0, 2.0]], b: vec![0.0, 0.0, 0.0, -Q, 0.0, 0.0, 0.0], c: vec![([0.0, 0.0], 0.0), ([2.0, 0.0], 0.0), ([2.0, 0.75], 0.0), ([0.75, 0.75], 0.25), ([0.75, 2.0], 0.0), ([0.0, 2.0], 0.0)] } }
                else { Lp { v: vec![[0.0, 0.0], [2.0, 0.0], [2.0, 0.75], [0.75, 0.75], [0.75, 2.0], [0.0, 2.0]], b: vec![0.0; 6], c: vec![] } });
            if r.b(2) == 0 { s.holes.push(([0.375, 0.375], 0.125)); } }
        _ => { // a frame with a rounded square hole
            s.outer = Some(rect(2.0, 2.0, [0.0; 4])); let q = core::array::from_fn(|_| [0.0, 0.25][r.b(2)]); s.rholes.push(rect(1.0, 1.0, q).shift([0.5, 0.5])); }
    }
    s
}
fn mul(a: [[f64; 3]; 3], b: [[f64; 3]; 3]) -> [[f64; 3]; 3] { core::array::from_fn(|i| core::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum())) }
fn rot(axis: usize, (s, c): (f64, f64)) -> [[f64; 3]; 3] {
    let mut m = [[0.0; 3]; 3]; m[axis][axis] = 1.0; let (i, j) = ((axis + 1) % 3, (axis + 2) % 3);
    m[i][i] = c; m[j][j] = c; m[i][j] = -s; m[j][i] = s; m
}
const I3: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
fn quarter(r: &mut Rng) -> (f64, f64) { [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)][r.b(4)] }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind { Lattice, Hair, Tilt, Free }
fn scene(seed: u64) -> (Kind, f64, Solid, Solid) {
    let mut r = Rng(seed.wrapping_mul(0x2545F4914F6CDD1D) ^ 0xABCDEF);
    for _ in 0..4 { r.n(); }
    let kind = match r.b(10) { 0..=4 => Kind::Lattice, 5 | 6 => Kind::Hair, 7 | 8 => Kind::Tilt, _ => Kind::Free };
    let high = |r: &mut Rng| [0.5, 0.75, 1.0][r.b(3)];
    let a = Solid { s: shape(&mut r), h: high(&mut r), r: I3, t: [0.0; 3] };
    let mut b = Solid { s: shape(&mut r), h: high(&mut r), r: I3, t: [0.0; 3] };
    // Mostly upright: that is where flat faces share planes.
    let m = if r.b(3) > 0 { rot(2, quarter(&mut r)) } else { let (x, y, z) = (quarter(&mut r), quarter(&mut r), quarter(&mut r)); mul(rot(2, z), mul(rot(1, y), rot(0, x))) };
    b.r = match kind {
        Kind::Tilt => mul(rot(r.b(3), (r.u() * 6.0).sin_cos()), m),
        Kind::Free => mul(rot(0, (r.u() * 6.0).sin_cos()), mul(rot(1, (r.u() * 6.0).sin_cos()), m)),
        _ => m,
    };
    // put a lattice point of B's box on a lattice point of A's box, near A's top as often as not
    let bx = |s: &Solid| match (&s.s.outer, &s.s.disc) { (Some(l), _) => { let m = |k: usize| l.v.iter().map(|v| v[k]).fold(0.0, f64::max); [m(0), m(1).max(if l.v.len() == 2 { 0.5 } else { 0.0 })] } _ => [1.0, 1.0] };
    let pick = |r: &mut Rng, s: &Solid| { let b = bx(s); let p = |r: &mut Rng, w: f64| match r.b(5) { 0 | 1 => 0.0, 2 => w, _ => 0.25 * r.b((w / 0.25) as usize + 1) as f64 }; [p(r, b[0]), p(r, b[1]), [0.0, s.h, s.h][r.b(3)]] };
    let (pa, pb) = (pick(&mut r, &a), pick(&mut r, &b));
    let at = b.put(pb);
    b.t = core::array::from_fn(|k| pa[k] - at[k]);
    let mut off = 0.0;
    if kind == Kind::Hair {
        off = [30.0, -30.0, 300.0, -300.0][r.b(4)] * Tol::witness().eps();
        let k = r.b(3); b.t[k] += off;
        if r.b(2) == 0 { let k = r.b(3); b.t[k] += [30.0, -30.0][r.b(2)] * Tol::witness().eps(); }
    }
    (kind, off, a, b)
}
fn prog(l: &Lp) -> LoopProgram<Formula> {
    if !l.c.is_empty() {
        let (n, c) = (l.c.len(), &l.c);
        let dir = |i: usize| { let (p, q) = (c[i % n].0, c[(i + 1) % n].0); let l = (q[0] - p[0]).hypot(q[1] - p[1]); ProgramStep::Toward { dx: scl((q[0] - p[0]) / l), dy: scl((q[1] - p[1]) / l) } };
        let back = |i: usize, r: f64, to: usize| { let (p, q) = (c[i].0, c[to % n].0); let l = (q[0] - p[0]).hypot(q[1] - p[1]); len2([p[0] + (q[0] - p[0]) * r / l, p[1] + (q[1] - p[1]) * r / l]) };
        let mut s = vec![ProgramStep::Start(len2(c[0].0))];
        let mut pending = false;
        for i in 1..n {
            let f = c[i].1;
            if f > 0.0 { if !pending { s.push(dir(i - 1)); } s.push(ProgramStep::Fillet(len(f))); pending = true; if i + 1 < n { s.push(dir(i)); } else { s.push(ProgramStep::CloseTo); } continue; }
            let to = back(i, -f, i + n - 1);
            s.push(if pending { ProgramStep::FarEndTo(to) } else { ProgramStep::LineTo(ProgramTarget::Point(to)) });
            pending = false;
            if f < 0.0 { s.push(ProgramStep::ArcTo(ProgramArcData::Bulge { target: ProgramTarget::Point(back(i, -f, i + 1)), b: scl(-Q) })); }
        }
        if !pending { s.push(ProgramStep::LineTo(ProgramTarget::Start)); }
        return LoopProgram::Chain(s);
    }
    let n = l.v.len();
    let mut s = vec![ProgramStep::Start(len2(l.v[0]))];
    for i in 0..n {
        let target = if i + 1 == n { ProgramTarget::Start } else { ProgramTarget::Point(len2(l.v[i + 1])) };
        s.push(if l.b[i] == 0.0 { ProgramStep::LineTo(target) } else { ProgramStep::ArcTo(ProgramArcData::Bulge { target, b: scl(l.b[i]) }) });
    }
    LoopProgram::Chain(s)
}
fn motion(s: &Solid) -> RigidMotion<f64> {
    // axis-angle of s.r
    let m = s.r;
    let tr = m[0][0] + m[1][1] + m[2][2];
    let ang = ((tr - 1.0) / 2.0).clamp(-1.0, 1.0).acos();
    if ang < 1e-12 { return RigidMotion::translation(geom_core::Vec3::new(s.t[0], s.t[1], s.t[2])).unwrap(); }
    let mut ax = [m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1]];
    if (ang - core::f64::consts::PI).abs() < 1e-6 {
        let k = (0..3).max_by(|&i, &j| m[i][i].total_cmp(&m[j][j])).unwrap();
        ax = core::array::from_fn(|i| if i == k { (m[k][k] + 1.0) / 2.0 } else { (m[i][k] + m[k][i]) / 4.0 });
    }
    editor_core::rotate_then_translate(ax, ang, s.t, fixture::band()).unwrap()
}
fn put(doc: ProfileDoc, s: &Solid) -> ProfileDoc {
    let mut loops = Vec::new();
    let circle = |c: [f64; 2], r: f64| LoopProgram::Circle { centre: c.map(len), radius: len(r) };
    if let Some(l) = &s.s.outer { loops.push(prog(l)); }
    if let Some((c, r)) = s.s.disc { loops.push(circle(c, r)); }
    for &(c, r) in &s.s.holes { loops.push(circle(c, r)); }
    for l in &s.s.rholes { loops.push(prog(l)); }
    let (doc, profile) = insert(doc, Node::Profile(ProfileProgram { loops: loops.into_iter().map(Into::into).collect(), ids: Vec::new(), on: None }));
    let (doc, body) = insert(doc, Node::Extrude { profile: profile.into(), distance: len(s.h), slide: editor_core::straight() });
    fixture::in_world(doc, body, &motion(s)).0
}
fn read(parts: &[&Solid]) -> (Vec<String>, Vec<String>) {
    let doc = parts.iter().fold(ProfileDoc::empty_derived("r1", Tol::witness()), |d, s| put(d, s));
    let ev = fixture::run(&doc, &EvalOptions::default());
    let mut rows = Vec::new();
    for (id, r) in ev.stands() { if let Err(NodeStanding::Failed { .. }) = r { println!("FAILED {}", format!("{:?}", ev.node_error(id)).chars().take(400).collect::<String>()); } }
    let p = editor_core::product_recorded(&doc, &ev, Tol::witness()).expect("product");
    for c in p.coincidences.iter().chain(p.assembles.iter().filter_map(|a| a.gather.as_ref().ok()).flat_map(|g| g.coincidences.iter())) { rows.push(format!("{:?}", c.row.relation)); }
    rows.sort();
    let f = fixture::at_rest(&doc, &ev).expect("gathers");
    (rows, f.iter().map(ToString::to_string).collect())
}
#[test]
fn run() {
    let get = |k: &str, d: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (from, n) = (get("R1_FROM", 0), get("R1_N", 200));
    let thr = (3.0 * Tol::witness().eps()).max(3e-8);
    let hair = 30.0 * Tol::witness().eps();
    let next = AtomicUsize::new(0);
    std::thread::scope(|sc| { for _ in 0..4 { std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(sc, || loop {
        let i = next.fetch_add(1, Ordering::Relaxed) as u64;
        if i >= n { break; }
        let seed = from + i;
        let (kind, _off, mut a, mut b) = scene(seed);
        if get("R1_STRIP", 0) == 1 { for s in [&mut a, &mut b] { s.s.holes.clear(); if let Some(l) = &mut s.s.outer { if l.c.len() == 4 && l.c.iter().all(|c| c.1 >= 0.0) { l.v = l.c.iter().map(|c| c.0).collect(); l.b = vec![0.0; 4]; for c in &mut l.c { c.1 = 0.0; } } } } }
        let mut rng = Rng(seed);
        let (p, at) = pen(&a, &b, &mut rng);
        let class = if p > hair * 0.5 && p > thr { "OVER" } else if p < -1e-3 || (matches!(kind, Kind::Hair) && p < -hair * 0.5 && hair * 0.5 > thr) { "APART" } else if matches!(kind, Kind::Lattice) && p.abs() < 1e-5 { "TOUCH" } else { "NEAR" };
        let got = std::panic::catch_unwind(|| read(&[&a, &b]));
        let (rows, finds) = match got { Ok(x) => x, Err(_) => { println!("S {seed} {kind:?} {class} PANIC"); continue; } };
        let wrong = finds.is_empty() && (class == "OVER" || class == "TOUCH" && rows.is_empty()) || class == "APART" && !rows.is_empty();
        let mut kinds: Vec<&str> = finds.iter().map(|f| if f.contains(" overlap, bounded by ") { "overlap" } else if f.contains("not decided") || f.contains("undecided") { "undec" } else { "other" }).collect();
        kinds.sort(); kinds.dedup();
        println!("S {seed} {kind:?} {class} arcs{}{} p={p:.3e} rows={rows:?} finds={} {kinds:?}{}", a.s.arcs() as u8, b.s.arcs() as u8, finds.len(), if wrong { format!(" WRONG at {at:?}") } else { String::new() });
        if get("R1_V", 0) == 1 { println!("{a:?}\n{b:?}\n{at:?}"); for f in &finds { println!("   - {f}"); } }
    }).unwrap(); } });
}
/// Ordinary scenes named by hand: (name, A, B).
fn hand() -> Vec<(&'static str, Solid, Solid)> {
    let e = 1.0 * Tol::witness().eps();
    let bl = |w: f64, d: f64, h: f64, at: [f64; 3]| Solid { s: Shape { outer: Some(rect(w, d, [0.0; 4])), disc: None, holes: vec![], rholes: vec![] }, h, r: I3, t: at };
    let post = |r: f64, h: f64, at: [f64; 3]| Solid { s: Shape { outer: None, disc: Some(([0.0, 0.0], r)), holes: vec![], rholes: vec![] }, h, r: I3, t: at };
    let half = |h: f64, at: [f64; 3], q: usize| Solid { s: Shape { outer: Some(Lp { v: vec![[-0.5, 0.0], [0.5, 0.0]], b: vec![0.0, 1.0], c: vec![] }), disc: None, holes: vec![], rholes: vec![] }, h, r: rot(2, [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)][q]), t: at };
    let round = || Solid { s: Shape { outer: Some(rect(4.0, 3.0, [0.0, 0.25, 0.0, 0.0])), disc: None, holes: vec![], rholes: vec![] }, h: 1.0, r: I3, t: [0.0; 3] };
    let hole = |r: f64| { let mut p = bl(4.0, 3.0, 1.0, [0.0; 3]); p.s.holes.push(([3.0, 1.5], r)); p };
    let mut out = vec![
        ("block beside, foot on top's plane, over the rounded end", round(), bl(1.0, 2.0, 0.5, [4.0, -1.0, 1.0])),
        ("block beside whole rounded side, level", round(), bl(1.0, 3.0, 1.0, [4.0, 0.0, 0.0])),
        ("block beside straight side, level", round(), bl(1.0, 1.0, 1.0, [4.0, 1.0, 0.0])),
        ("block beside straight side from where the arc ends, level", round(), bl(1.0, 1.0, 1.0, [4.0, 0.25, 0.0])),
        ("two rounded plates side by side, level", round(), { let mut p = round(); p.t = [4.0, 0.0, 0.0]; p }),
        ("two rounded plates stacked", round(), { let mut p = round(); p.t = [0.0, 0.0, 1.0]; p }),
        ("two holed plates stacked", hole(0.5), { let mut p = hole(0.5); p.t = [0.0, 0.0, 1.0]; p }),
        ("two holed plates side by side", hole(0.5), { let mut p = hole(0.5); p.t = [4.0, 0.0, 0.0]; p }),
        ("post on the plate", round(), post(0.5, 1.0, [2.0, 1.5, 1.0])),
        ("post filling the hole, level", hole(0.5), post(0.5, 1.0, [3.0, 1.5, 0.0])),
        ("post filling the hole, standing proud", hole(0.5), post(0.5, 2.0, [3.0, 1.5, 0.0])),
        ("post over the hole, its own size", hole(0.5), post(0.5, 1.0, [3.0, 1.5, 1.0])),
        ("washer post over the hole, wider", hole(0.5), post(0.75, 1.0, [3.0, 1.5, 1.0])),
        ("loose post in the hole", hole(0.5), post(0.4, 1.0, [3.0, 1.5, 0.0])),
        ("post tangent to the plate's side, level", round(), post(0.5, 1.0, [4.5, 1.5, 0.0])),
        ("post tangent, foot on top's plane", round(), post(0.5, 1.0, [4.5, 1.5, 1.0])),
        ("half round, flat side to the plate, level", round(), half(1.0, [4.0, 1.5, 0.0], 3)),
        ("half round, flat side to the plate, foot on top's plane", round(), half(1.0, [4.0, 1.5, 1.0], 3)),
        ("half round on the plate, flat side flush with the side", round(), half(1.0, [4.0, 1.5, 1.0], 1)),
        ("half round on the plate, inside", round(), half(1.0, [2.0, 1.5, 1.0], 1)),
        ("half round, flat to a plain plate, level", bl(4.0, 3.0, 1.0, [0.0; 3]), half(1.0, [4.0, 1.5, 0.0], 3)),
        ("two half rounds back to back", half(1.0, [0.0; 3], 0), half(1.0, [0.0; 3], 2)),
        ("two half rounds back to back, half as high", half(1.0, [0.0; 3], 0), half(0.5, [0.0; 3], 2)),
        ("two half rounds back to back, slid", half(1.0, [0.0; 3], 0), half(1.0, [0.25, 0.0, 0.0], 2)),
        ("block touching the rounded arc's middle", round(), bl(1.0, 1.0, 1.0, [4.0, -1.0, 0.0])),
        ("wall on the plate beside the hole", hole(0.5), bl(0.25, 3.0, 1.0, [2.0, 0.0, 1.0])),
        ("wall on the plate tangent to the hole", hole(0.5), bl(0.25, 3.0, 1.0, [2.25, 0.0, 1.0])),
        ("wall on the plate across the hole", hole(0.5), bl(0.25, 3.0, 1.0, [3.0, 0.0, 1.0])),
        ("thin block beside, below the top, straight side", round(), bl(1.0, 1.0, 0.5, [4.0, 1.0, 0.25])),
        ("thin block beside, below the top, over the arc's end", round(), bl(1.0, 1.0, 0.5, [4.0, -0.5, 0.25])),
        ("post in a corner of an L-less block, touching two sides", bl(1.0, 1.0, 1.0, [0.0; 3]), post(0.5, 1.0, [0.5, 0.5, 1.0])),
        ("block with hole beside block with hole, corner to corner", hole(0.5), { let mut p = hole(0.5); p.t = [4.0, 3.0, 0.0]; p }),
    ];
    for (n, k) in [("2", 2.0), ("5", 5.0), ("30", 30.0), ("-2", -2.0), ("-5", -5.0), ("-30", -30.0)] {
        let name: &'static str = Box::leak(format!("block beside straight side, level, off by {n} eps").into_boxed_str());
        out.push((name, round(), bl(1.0, 1.0, 1.0, [4.0 + k * e, 1.0, 0.0])));
    }
    for depth in [1e-3, 1e-4, 1e-5, 1e-6, 1e-7] {
        let mut plate = bl(4.0, 4.0, 1.0, [0.0; 3]); plate.s.holes.push(([2.0, 2.0], 1.01));
        let name: &'static str = Box::leak(format!("disc over a hole, crescent {depth} deep").into_boxed_str());
        out.push((name, plate, post(1.0, 1.0, [2.0 + 0.01 + depth, 2.0, 1.0])));
    }
    for k in [0.0, 0.5, 2.0, 5.5, 9.0, 30.0] {
        let l = |n: String| -> &'static str { Box::leak(n.into_boxed_str()) };
        out.push((l(format!("cylinder copies across the axis by {k} eps")), post(0.5, 1.0, [0.0; 3]), post(0.5, 1.0, [k * e, 0.0, 0.0])));
        out.push((l(format!("cylinder copies along the axis by {k} eps")), post(0.5, 1.0, [0.0; 3]), post(0.5, 1.0, [0.0, 0.0, k * e])));
        out.push((l(format!("block copies across by {k} eps")), bl(1.0, 1.0, 1.0, [0.0; 3]), bl(1.0, 1.0, 1.0, [k * e, 0.0, 0.0])));
        for s in [1.0, -1.0] {
            out.push((l(format!("discs side by side, gap {} eps", s * k)), post(0.5, 1.0, [0.0; 3]), post(0.5, 1.0, [1.0 + s * k * e, 0.0, 0.0])));
            out.push((l(format!("discs end to end, gap {} eps", s * k)), post(0.5, 1.0, [0.0; 3]), post(0.5, 1.0, [0.0, 0.0, 1.0 + s * k * e])));
        }
    }
    out.push(("block with near corners rounded, beside a plain plate, level", bl(4.0, 3.0, 1.0, [0.0; 3]), Solid { s: Shape { outer: Some(rect(1.0, 1.0, [0.0, 0.0, 0.25, 0.0])), disc: None, holes: vec![], rholes: vec![] }, h: 1.0, r: rot(2, (-1.0, 0.0)), t: [4.0, 2.0, 0.0] }));
    let mut turned = bl(1.0, 1.0, 1.0, [4.0, 1.0, 1.0]); turned.r = rot(2, 0.3f64.sin_cos());
    out.push(("block at a corner on the side line, turned 0.3 rad", round(), turned));
    out
}
#[test]
fn by_hand() {
    for (name, a, b) in hand() {
        let mut rng = Rng(7);
        let (p, _) = pen(&a, &b, &mut rng);
        let got = std::panic::catch_unwind(|| read(&[&a, &b]));
        match got { Ok((rows, f)) => { println!("H {name} | p={p:.1e} | rows={} {:?} | finds={}", rows.len(), { let mut r = rows.clone(); r.dedup(); r }, f.len()); if std::env::var("R1_V").is_ok() { for x in &f { println!("   - {x}"); } } } Err(_) => println!("H {name} PANIC") }
    }
}
/// Every point where two parts touch is in both cells of some finding, with
/// nothing on record.
#[test]
fn covered() {
    use topo::{CensusContact as C, ValidationError as V};
    let get = |k: &str, d: u64| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    let (from, n) = (get("R1_FROM", 0), get("R1_N", 200));
    let next = AtomicUsize::new(0);
    let tally = [AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0)];
    std::thread::scope(|sc| { for _ in 0..3 { std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(sc, || loop {
        let i = next.fetch_add(1, Ordering::Relaxed) as u64;
        if i >= n { break; }
        let seed = from + i;
        let (kind, _off, a, b) = scene(seed);
        if !matches!(kind, Kind::Lattice | Kind::Tilt) { continue; }
        let mut rng = Rng(seed ^ 77);
        let f = |p: [f64; 3]| a.sd(p).min(b.sd(p));
        let mut touch: Vec<[f64; 3]> = Vec::new();
        let mut over = false;
        for k in 0..60 {
            let s = if k % 2 == 0 { &a } else { &b };
            let bx = s.local_box();
            let mut p = s.put([bx[0][0] + rng.u() * (bx[0][1] - bx[0][0]), bx[1][0] + rng.u() * (bx[1][1] - bx[1][0]), s.h * rng.u()]);
            let (mut v, mut h, mut fails) = (f(p), 0.1, 0);
            while h > 1e-10 {
                let q = core::array::from_fn(|k| p[k] + h * (rng.u() + rng.u() + rng.u() - 1.5) * if rng.b(3) == 0 { 0.02 } else { 1.0 });
                let w = f(q);
                if w > v { v = w; p = q; fails = 0; h *= 1.3; } else { fails += 1; if fails > 14 { h *= 0.6; fails = 0; } }
            }
            if v > 1e-6 { over = true; break; }
            if v > -1e-7 { touch.push(p); }
        }
        if over { tally[0].fetch_add(1, Ordering::Relaxed); continue; }
        if touch.is_empty() { continue; }
        let doc = [&a, &b].iter().fold(ProfileDoc::empty_derived("r1", Tol::witness()), |d, s| put(d, s));
        let ev = fixture::run(&doc, &EvalOptions::default());
        let body = editor_core::product_recorded(&doc, &ev, Tol::witness()).expect("product").body; let body: topo::Body<f64> = (*body).clone();
        let found = topo::validate_pseudomanifold(&body, &topo::ContactRecords::default(), Tol::witness()).err().unwrap_or_default();
        if found.iter().any(|e| !matches!(e, V::UnrecordedContact { .. })) { tally[1].fetch_add(1, Ordering::Relaxed); continue; }
        let dist = |x: [f64; 3], y: geom_core::Point3<f64>| ((x[0] - y.x).powi(2) + (x[1] - y.y).powi(2) + (x[2] - y.z).powi(2)).sqrt();
        let vert = |v, p| dist(p, *body.get_point(body.get_vertex(v).unwrap().point).unwrap());
        let edge = |e, p| { let c = body.stored_curve(e).unwrap(); let (t0, t1) = c.params(); let at = |s: f64| dist(p, c.carrier().eval(t0 + (t1 - t0) * s)); let (mut bs, mut bd) = (0.0, f64::INFINITY); for k in 0..=200 { let d = at(k as f64 / 200.0); if d < bd { bd = d; bs = k as f64 / 200.0; } } let mut h = 0.005; while h > 1e-10 { let (l, r) = (at((bs - h).max(0.0)), at((bs + h).min(1.0))); if l < bd { bd = l; bs = (bs - h).max(0.0); } else if r < bd { bd = r; bs = (bs + h).min(1.0); } else { h *= 0.5; } } bd };
        let face = |f, p: [f64; 3]| match body.face(f).unwrap().surface().unwrap() { geom::Surface::Plane { frame, .. } => (geom_core::Point3::new(p[0], p[1], p[2]) - frame.origin()).dot(frame.axis()).abs(), _ => 0.0 };
        let mut bad = Vec::new();
        for &p in &touch {
            let near = found.iter().any(|e| { let V::UnrecordedContact { contact, .. } = e else { return false }; let d = match *contact {
                C::VertexVertex { a, b } => vert(a, p).max(vert(b, p)), C::VertexOnFace { vertex, face: f } => vert(vertex, p).max(face(f, p)),
                C::VertexOnEdge { vertex, edge: e } => vert(vertex, p).max(edge(e, p)), C::EdgeFacePierce { edge: e, face: f } => edge(e, p).max(face(f, p)),
                C::EdgeEdgeCross { a, b, .. } | C::EdgeEdgeOverlap { a, b } => edge(a, p).max(edge(b, p)), C::EdgeFaceOverlap { edge: e, face: f } => edge(e, p).max(face(f, p)),
                C::ConformalPatch { finding } | C::FaceFaceTangent { finding } => face(finding.pair.a, p).max(face(finding.pair.b, p)) }; d < 3e-3 });
            if !near { bad.push(p); }
        }
        tally[2].fetch_add(1, Ordering::Relaxed);
        if !bad.is_empty() { tally[3].fetch_add(1, Ordering::Relaxed); println!("C {seed} {kind:?} touches={} uncovered={} at {:?} findings={}", touch.len(), bad.len(), bad[0], found.iter().map(|e| e.to_string().chars().take(70).collect::<String>()).collect::<Vec<_>>().join(" ; ")); }
    }).unwrap(); } });
    println!("over {:?} loud {:?} read {:?} uncovered {:?}", tally[0], tally[1], tally[2], tally[3]);
}
