//! Review probe for PR 12076: random turned outlines, shelled (or offset by
//! unlike moves), against a closed form of the reviewer's own.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction, missing_docs)]
use core::f64::consts::{PI, TAU};
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec2, Vec3, WorkAllowance};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use step_export::{StepOptions, step_string};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::{Revolution, RevolveAxis};
use topo::{AtRestBody, Body, ChartMove, FaceKey, FinishedBody};

type P = [f64; 2];
fn sub(a: P, b: P) -> P { [a[0] - b[0], a[1] - b[1]] }
fn add(a: P, b: P, s: f64) -> P { [a[0] + s * b[0], a[1] + s * b[1]] }
fn dot(a: P, b: P) -> f64 { a[0] * b[0] + a[1] * b[1] }
fn cross(a: P, b: P) -> f64 { a[0] * b[1] - a[1] * b[0] }
fn len(a: P) -> f64 { a[0].hypot(a[1]) }
fn dir(h: f64) -> P { [h.cos(), h.sin()] }
fn left(d: P) -> P { [-d[1], d[0]] }

struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn l(&mut self, a: f64, b: f64) -> f64 { 10f64.powf(self.r(a, b)) }
    fn b(&mut self, p: f64) -> bool { self.u() < p }
    fn pick(&mut self, n: usize) -> usize { (self.u() * n as f64) as usize % n }
}

/// A curve of the outline: a line by point and unit direction, or a circle
/// with the sense it is run in.
#[derive(Clone, Copy, Debug)]
enum C { L { p: P, d: P }, O { c: P, r: f64, s: f64 } }
impl C {
    /// Moved `t` to its left; `None` where a circle is used up.
    fn moved(self, t: f64) -> Option<C> {
        match self {
            C::L { p, d } => Some(C::L { p: add(p, left(d), t), d }),
            C::O { c, r, s } => { let q = r - s * t; (q > 0.0).then_some(C::O { c, r: q, s }) }
        }
    }
    fn image(self, x: P) -> P {
        match self {
            C::L { p, d } => add(p, d, dot(sub(x, p), d)),
            C::O { c, r, .. } => { let v = sub(x, c); add(c, v, r / len(v)) }
        }
    }
    fn heading(self, x: P) -> P {
        match self { C::L { d, .. } => d, C::O { c, s, .. } => { let v = sub(x, c); let n = len(v); let l = left(v); [s * l[0] / n, s * l[1] / n] } }
    }
}
/// Every meeting of two curves.
fn meets(a: C, b: C) -> Vec<P> {
    match (a, b) {
        (C::L { p, d }, C::L { p: q, d: e }) => { let x = cross(d, e); if x.abs() < 1e-13 { vec![] } else { vec![add(p, d, cross(sub(q, p), e) / x)] } }
        (C::L { p, d }, C::O { c, r, .. }) | (C::O { c, r, .. }, C::L { p, d }) => {
            let f = add(p, d, dot(sub(c, p), d)); let g = cross(d, sub(c, p)).abs(); let q = (r - g) * (r + g);
            if q < 0.0 { vec![] } else { vec![add(f, d, q.sqrt()), add(f, d, -q.sqrt())] }
        }
        (C::O { c, r, .. }, C::O { c: e, r: s, .. }) => {
            let v = sub(e, c); let g = len(v); if g < 1e-14 { return vec![]; }
            let u = [v[0] / g, v[1] / g]; let x = (g * g + (r - s) * (r + s)) / (2.0 * g); let q = (r - x) * (r + x);
            if q < 0.0 { vec![] } else { let f = add(c, u, x); vec![add(f, left(u), q.sqrt()), add(f, left(u), -q.sqrt())] }
        }
    }
}

#[derive(Clone, Debug)]
struct Out { v: Vec<P>, bulge: Vec<f64>, c: Vec<C>, crease: Vec<f64>, words: String }

struct Pen { h: f64, o: Out }
impl Pen {
    fn at(&self) -> P { *self.o.v.last().unwrap() }
    fn line(&mut self, crease: f64, l: f64) {
        self.h += crease; let a = self.at(); let d = dir(self.h);
        self.o.v.push(add(a, d, l)); self.o.bulge.push(0.0); self.o.c.push(C::L { p: a, d }); self.o.crease.push(crease);
        self.o.words += &format!("L({l:.3e},{crease:.1e})");
    }
    fn arc(&mut self, crease: f64, r: f64, t: f64) {
        self.h += crease; let a = self.at(); let s = t.signum(); let c = add(a, left(dir(self.h)), s * r);
        self.h += t; self.o.v.push(add(c, left(dir(self.h)), -s * r)); self.o.bulge.push((t / 4.0).tan());
        self.o.c.push(C::O { c, r, s }); self.o.crease.push(crease);
        self.o.words += &format!("A({r:.4e},{t:.4},{crease:.1e})");
    }
}

/// The moved outline's corners: `v[0]` and the last on the axis.
/// `Err` says why there is none. Curves move by `t[i]` to their left.
fn moved(o: &Out, t: &[f64]) -> Result<(Vec<P>, Vec<C>), String> {
    let n = o.c.len();
    let mut c = Vec::new();
    for i in 0..n { c.push(o.c[i].moved(t[i]).ok_or(format!("used-up {i}"))?); }
    let axis = C::L { p: [0.0, 0.0], d: [0.0, 1.0] };
    let near = |xs: Vec<P>, w: P| xs.into_iter().min_by(|a, b| len(sub(*a, w)).total_cmp(&len(sub(*b, w))));
    let mut v = vec![near(meets(c[0], axis), o.v[0]).ok_or("no pole")?];
    for i in 1..n {
        let x = o.v[i]; let (a, b) = (c[i - 1].image(x), c[i].image(x));
        let turn = cross(c[i - 1].heading(a), c[i].heading(b)).abs();
        let alike = (t[i - 1] - t[i]).abs() < 1e-15;
        let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        let p = if alike && turn < 1e-6 { // first order along the joint; the rest is under 1e-12
            let k = turn / 2.0 * t[i] * cross(c[i - 1].heading(a), c[i].heading(b)).signum();
            add(mid, c[i].heading(b), -k)
        } else {
            // the crossing nearest the point the old one is taken to
            let w = if alike { add(mid, o.c[i].heading(x), -t[i] * (o.crease[i] / 2.0).tan()) } else { x };
            near(meets(c[i - 1], c[i]), w).ok_or(format!("part {i}"))?
        };
        v.push(p);
    }
    v.push(near(meets(c[n - 1], axis), o.v[n]).ok_or("no pole")?);
    for i in 0..n {
        let (a, b) = (v[i], v[i + 1]);
        match (c[i], o.c[i]) {
            (C::L { d, .. }, _) => if dot(sub(b, a), d) <= 0.0 { return Err(format!("inverted {i} by {:.1e}", dot(sub(b, a), d))) },
            (C::O { c, s, .. }, C::O { c: c0, .. }) => {
                let ang = |c: P, a: P, b: P| (s * cross(sub(a, c), sub(b, c))).atan2(dot(sub(a, c), sub(b, c)));
                let (w, w0) = (ang(c, a, b), ang(c0, o.v[i], o.v[i + 1]));
                let near = |x: f64| if x < -1.0 { x + TAU } else { x };
                if near(w) <= 0.0 && near(w0) > 0.0 { return Err(format!("inverted {i} by {:.1e} rad", w)) }
            }
            _ => {}
        }
    }
    if std::env::var("AT").is_ok() { eprintln!("REF {t:?} ; {v:?} ; {c:?} ; {:?} ; {:?}", o.v, o.c) }
    Ok((v, c))
}

/// `∮ A(ρ) dh` over the outline, by Gauss on each piece.
fn turned(v: &[P], c: &[C], a: &dyn Fn(f64) -> f64) -> (f64, f64) {
    let (mut vol, mut area) = (0.0, 0.0);
    const G: [(f64, f64); 5] = [(0.0, 0.568_888_888_888_888_9), (0.538_469_310_105_683_1, 0.478_628_670_499_366_47), (-0.538_469_310_105_683_1, 0.478_628_670_499_366_47), (0.906_179_845_938_664, 0.236_926_885_056_189_08), (-0.906_179_845_938_664, 0.236_926_885_056_189_08)];
    for i in 0..c.len() {
        let (p, q) = (v[i], v[i + 1]); let n = 400;
        for k in 0..n { for (x, w) in G {
            let s = (k as f64 + 0.5 + x / 2.0) / n as f64; let w = w / 2.0 / n as f64;
            let (rho, dh, dl) = match c[i] {
                C::L { .. } => { let d = sub(q, p); (p[0] + s * d[0], d[1], len(d)) }
                C::O { c, r, s: sg } => {
                    let (a, b) = (sub(p, c), sub(q, c)); let mut t = cross(a, b).atan2(dot(a, b));
                    if sg * t < -1.0 { t += sg * TAU }
                    let f = a[1].atan2(a[0]) + s * t; (c[0] + r * f.cos(), r * t * f.cos(), (r * t).abs())
                }
            };
            vol += w * a(rho) * dh; area += w * TAU * rho * dl;
        } }
    }
    (vol, area)
}
/// The area within `ρ` of a wedge of angle `al` whose sides are moved in by `t`.
fn wedge(al: f64, t: f64) -> impl Fn(f64) -> f64 {
    move |rho: f64| {
        if t == 0.0 { return al * rho * rho / 2.0 }
        let r0 = t / (al / 2.0).sin(); if rho <= r0 { return 0.0 }
        let f = |r: f64| r * r / 2.0 * (al / 2.0) - (r * r / 2.0 * (t / r).asin() + t / 2.0 * (r * r - t * t).max(0.0).sqrt());
        2.0 * (f(rho) - f(r0))
    }
}

fn revolved(o: &Out, turn: Option<f64>, tol: Tol) -> Result<AtRestBody<f64>, String> {
    let n = o.c.len();
    let mut chain: Vec<_> = (0..n).map(|i| (Point2::new(o.v[i][0], o.v[i][1]), o.bulge[i])).collect();
    chain.push((Point2::new(0.0, o.v[n][1]), 0.0));
    let p = Profile::new(SketchPlane::xy(), vec![bulge_loop(chain)]).validate(tol).map_err(|e| format!("GATE profile {e:?}"))?;
    let axis = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    let b = sweep::revolve(&p, axis, turn.map_or(Revolution::Full, Revolution::Partial), tol).map_err(|e| format!("GATE revolve {e:?}"))?.body;
    topo::finish(topo::Built::of(b.into_body()), tol).map_err(|e| format!("GATE finish {e:?}"))
}
fn vol(b: &AtRestBody<f64>, tol: Tol) -> Result<(f64, f64), String> {
    let r = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).map_err(|e| format!("MEASURE {e:?}"))?.enclosure;
    Ok((r.volume, r.volume_pad))
}
fn through_step(b: &AtRestBody<f64>, tol: Tol) -> Result<AtRestBody<f64>, String> {
    let text = step_string(b, &StepOptions::default(), tol).map_err(|e| format!("GATE export {e:?}"))?;
    match import_step(&text, &ImportOptions::default(), tol) {
        Ok(StepImport::Solid { body, .. }) => Ok(body), Ok(_) => Err("GATE import no solid".into()),
        Err(e) => Err(format!("GATE import {}", e.render().lines().next().unwrap_or("").to_string())),
    }
}
fn pose() -> Affine3<f64> {
    Affine3::translation(Vec3::new(3.1, -2.7, 1.9)) * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 0.7)
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), 1.1)
}
fn rho_h(b: &Body<f64>) -> Vec<P> { b.vertex_points().map(|(_, p)| [p.x.hypot(p.z), p.y]).collect() }

/// The body's own meridian curves, and its corners by them.
fn own(b: &Body<f64>) -> String {
    let mut o = String::new();
    for (k, _) in b.faces() {
        let q = format!("{:?}", b.face_surface(k).unwrap());
        o += &format!("  FACE {k:?} {}\n", q.chars().take(420).collect::<String>());
    }
    o
}
fn pieces_of(b: &Body<f64>, o: &Out) -> Result<Vec<(usize, Vec<FaceKey>)>, String> {
    let mut out: Vec<(usize, topo::SurfaceKey, Vec<FaceKey>)> = vec![];
    for (fk, _) in b.faces() {
        let mut ps: Vec<P> = vec![];
        for (lk, _, _) in b.face(fk).unwrap().loops() {
            if let topo::LoopBoundary::Cycle { first } = b.get_loop(lk).unwrap().boundary {
                for he in b.loop_cycle(first).unwrap() { let v = b.get_half_edge(he).unwrap().start; let p = topo::readback::vertex_point(b, v).unwrap(); ps.push([p.x.hypot(p.z), p.y]); }
            }
        }
        let i = (0..o.c.len()).find(|&i| [o.v[i], o.v[i + 1]].iter().all(|w| w[0] < 1e-12 || ps.iter().any(|p| len(sub(*p, *w)) < 1e-10))
            && ps.iter().all(|p| len(sub(*p, o.v[i])) < 1e-10 || len(sub(*p, o.v[i + 1])) < 1e-10)).ok_or("GATE face unmatched")?;
        let k = b.get_face(fk).unwrap().surface;
        if let Some(g) = out.iter_mut().find(|g| g.1 == k) { if g.0 != i { return Err("GATE shared chart".into()) } g.2.push(fk) } else { out.push((i, k, vec![fk])) }
    }
    Ok(out.into_iter().map(|g| (g.0, g.2)).collect())
}

fn short(s: &str) -> String { s.replace('\n', " ").replace('|', "/").chars().take(330).collect() }

/// One line per question asked.
fn say(id: &str, src: &str, mode: &str, o: &Out, eps: f64, want: &Result<(f64, f64, Vec<P>), String>, got: Result<(f64, f64, Vec<P>), String>) {
    let (kind, note) = match (&got, want) {
        (Ok((v, pad, ps)), Ok((w, area, cs))) => {
            let dv = (v - w).abs();
            let same = |i: usize| i > 0 && match (o.c.get(i - 1), o.c.get(i)) { (Some(C::O { c, r, .. }), Some(C::O { c: d, r: q, .. })) => len(sub(*c, *d)) < 1e-7 && (r - q).abs() < 1e-7, _ => false };
            let far = cs.iter().enumerate().filter(|&(i, _)| !same(i + (o.c.len() + 1 - cs.len()) / 2)).map(|(_, c)| c).map(|c| ps.iter().map(|p| len(sub(*p, *c))).fold(f64::MAX, f64::min)).fold(0.0, f64::max);
            if std::env::var("AT").is_ok() { eprintln!("GOT {id} {src} {mode} {cs:?} ; {ps:?}") }
            let ok = dv <= pad + 1e-11 + 1e-12 * w.abs() + eps * area;
            (if ok { "OK" } else { "WRONG" }, format!("dv {dv:.2e} rel {:.2e} pad {pad:.1e} corner {far:.2e} vol {v:.15e}", dv / (eps * area)))
        }
        (Ok((v, pad, _)), Err(e)) => ("UNEXPECTED", format!("built {v:.12e} pad {pad:.1e} where {e}")),
        (Err(e), Ok(_)) => (if e.starts_with("GATE") { "GATE" } else { "REFUSED" }, short(e)),
        (Err(e), Err(w)) => (if e.starts_with("GATE") { "GATE" } else { "rightly" }, format!("{w}: {}", short(e))),
    };
    println!("{id}|{src}|{mode}|{kind}|{note}|{}", o.words);
}

fn guarded<R>(f: impl FnOnce() -> Result<R, String>) -> Result<R, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|e| Err(format!("PANIC {}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default())))
}

fn family(fam: &str, g: &mut Rng) -> (Out, f64) {
    let start = |r: f64| Pen { h: 0.0, o: Out { v: vec![[0.0, 0.0], [r, 0.0]], bulge: vec![0.0], c: vec![C::L { p: [0.0, 0.0], d: [1.0, 0.0] }], crease: vec![0.0], words: format!("F({r:.4})") } };
    let mut w = g.r(0.02, 0.08);
    let mut p = start(g.r(0.8, 2.5));
    let cr = |g: &mut Rng| match fam {
        "crease" | "short" | "tiny" | "flatcrease" => { let s = if g.b(0.5) { 1.0 } else { -1.0 }; if g.b(0.15) { 0.0 } else { s * g.l(-13.0, -2.0) } }
        _ => 0.0,
    };
    match fam {
        "smooth" | "crease" | "wedge" | "tiny" | "flat" | "flatcrease" => {
            if fam == "tiny" { w = g.l(-3.0, -1.3) }
            // a foot, sharp or rounded, then alternating pieces, then the top
            let n = 2 + g.pick(4); let mut arc = g.b(0.7);
            if !arc { p.h = g.r(0.9, 2.2); }
            for _ in 0..n {
                let c = if p.o.c.len() == 1 && !arc { 0.0 } else { cr(g) };
                if arc {
                    let to = g.r(0.35, 2.6); let mut t = to - p.h; if t.abs() < 0.1 { t = 0.25 }
                    let r = if fam == "tiny" { g.l(-2.5, 1.3) } else { g.l(-1.0, 0.3) };
                    let r = if t > 0.0 { r.max(w * 1.2) } else { r };
                    p.arc(c, r, t); arc = g.b(0.5);
                } else { let l = g.r(0.1, 0.6); p.line(c, l); arc = true; }
            }
            if p.h > 0.4 && g.b(0.4) { let (c, r) = (cr(g), g.r(w * 1.3, 0.3)); let h = p.h; p.arc(c, r, PI - h - c) } else { p.h = PI }
        }
        // a small piece between two joints, near the size that creases use up
        "short" => {
            let (r, r2) = (g.r(0.1, 0.8), g.r(0.1, 0.8)); let l = g.l(-7.0, -2.0);
            let h = g.r(0.4, 1.2);
            let (c0, c1, c2) = (cr(g), cr(g), cr(g));
            p.arc(c0, r, h);
            if g.b(0.5) { p.line(c1, l) } else { let s = if g.b(0.5) { 1.0 } else { -1.0 }; let q = g.r(0.1, 0.8); p.arc(c1, q, s * l) }
            let h = PI - p.h - c2; let _ = r2; p.arc(c2, r2, h * 0.6); p.line(0.0, 0.1); p.h = PI;
        }
        "used" => {
            let r = w * (1.0 + g.l(-9.0, -0.5)); p.o.words += &format!("used-to {:.2e}", r - w); let h = g.r(0.5, 2.2);
            p.arc(0.0, r, h);
            if g.b(0.5) { p.line(0.0, 0.4) } else { let q = g.l(-1.0, 0.8); p.arc(0.0, q, g.r(0.2, 0.5)) }
            p.h = PI;
        }
        // straight pieces that turn by a hair at each joint
        "lines" => { p.h = g.r(0.8, 2.0); p.line(0.0, g.r(0.2, 0.6)); for _ in 0..1 + g.pick(2) { let c = (if g.b(0.5) { 1.0 } else { -1.0 }) * g.l(-13.0, -4.0); p.line(c, g.r(0.05, 0.6)) } p.h = PI; }
        // a bullet: any side, then a ball about the axis that runs into it
        "dome" | "wedgedome" => {
            let r = g.r(0.1, 0.4); let lean = g.r(0.9, 1.7); let c = if g.b(0.5) { 0.0 } else { let s = if g.b(0.5) { 1.0 } else { -1.0 }; s * g.l(-13.0, -2.0) };
            p.arc(0.0, r, lean); if g.b(0.6) { p.line(0.0, g.r(0.1, 0.5)) }
            // the ball's centre on the axis and on the normal at the pen
            p.h += c; let n = left(dir(p.h)); let a = p.at(); let q = a[0] / -n[0]; let ctr = add(a, n, q);
            p.o.v.push([0.0, ctr[1] + q]); let t = PI - p.h; p.o.bulge.push((t / 4.0).tan()); p.o.c.push(C::O { c: [0.0, ctr[1]], r: q, s: 1.0 }); p.o.crease.push(c);
            p.o.words += &format!("D({q:.4},{c:.1e})"); return (p.o, w);
        }
        _ => panic!("{fam}"),
    }
    let a = p.at(); p.o.v.push([0.0, a[1]]); p.o.bulge.push(0.0); p.o.c.push(C::L { p: a, d: [-1.0, 0.0] }); p.o.crease.push(0.0);
    (p.o, w)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (fam, from, to, srcs) = (a[1].as_str(), a[2].parse::<u64>().unwrap(), a[3].parse::<u64>().unwrap(), a.get(4).map_or("native", |s| s));
    std::panic::set_hook(Box::new(|_| {}));
    let tol = Tol::witness(); let eps = tol.eps();
    for k in from..to {
        let mut g = Rng(k.wrapping_mul(0x1234_5678_9ABC_DEF1) ^ (fam.len() as u64) << 40 ^ fam.as_bytes()[0] as u64);
        let mixed = fam.starts_with("mix-");
        let base = fam.trim_start_matches("mix-");
        let (o, w) = family(base, &mut g);
        if o.v[1..o.c.len()].iter().any(|v| v[0] < 0.25) || o.v[o.c.len() - 1][1] < 0.05 { continue }
        // a torus that crosses itself, or comes to as the wall moves it, is another refusal
        if o.c.iter().any(|c| matches!(c, C::O { c, r, .. } if c[0] != 0.0 && c[0] - r < 0.1)) { continue }
        let al = (base.starts_with("wedge")).then(|| g.r(0.6, 2.8));
        let id = format!("{fam}{k}");
        let (f0, f1) = (al.map_or(wedge(TAU, 0.0), |x| wedge(x, 0.0)), al.map_or(wedge(TAU, 0.0), |x| wedge(x, w)));
        // a flat cut parallel to the axis, across the joints
        let cut = fam.starts_with("flat").then(|| { let (a, b) = o.v[1..o.c.len()].iter().fold((9.0f64, 0.0f64), |(a, b), v| (a.min(v[0]), b.max(v[0]))); let _ = b; g.r(0.3, 0.95) * a });
        let seg = |b: f64| move |r: f64| if r <= b { PI * r * r } else { PI * r * r - (r * r * (b / r).acos() - b * (r * r - b * b).sqrt()) };
        let (f0, f1): (Box<dyn Fn(f64) -> f64>, Box<dyn Fn(f64) -> f64>) = match cut { Some(b) => (Box::new(seg(b)), Box::new(seg(b - w))), None => (Box::new(f0), Box::new(f1)) };
        let (v0, a0) = turned(&o.v, &o.c, &*f0);
        let native = guarded(|| { let b = revolved(&o, al, tol)?; let Some(x) = cut else { return Ok(b) };
            let tool = topo::finish(topo::Built::of(sweep::test_support::brick::<f64>((-5.0, x), (-1.0, 9.0), (-5.0, 5.0), tol)), tol).map_err(|e| format!("GATE tool {e:?}"))?;
            topo::intersect(&b, &tool, tol).map_err(|e| format!("GATE cut {e:?}")).and_then(|r| r.body().map(|b| b.body.clone()).ok_or("GATE cut empty".to_string())) });
        if let Err(e) = &native { println!("{id}|native|build|GATE|{}|{}", short(e), o.words); continue }
        let native = native.unwrap();
        if mixed {
            let n = o.c.len();
            let sets: Vec<Vec<f64>> = (0..4).map(|_| { let s = if g.b(0.5) { 1.0 } else { -1.0 }; let d = s * g.r(0.01, 0.09); let how = g.pick(4); let odd = g.pick(n); let part = [0.0, d + g.l(-13.0, -3.0), -d, d * g.r(0.2, 3.0)][how]; (0..n).map(|i| if i == odd { part } else { d }).collect() }).collect();
            let groups = match pieces_of(&native, &o) { Ok(g) => g, Err(e) => { println!("{id}|native|mix|GATE|{e}|{}", o.words); continue } };
            for t in sets {
                let want = moved(&o, &t).map(|(v, c)| { let (x, a) = turned(&v, &c, &*f0); (x, a, v[1..v.len() - 1].to_vec()) });
                let got = guarded(|| {
                    let mut b: Body<f64> = (*native).clone();
                    let mv: Vec<_> = groups.iter().map(|(i, f)| ChartMove { faces: f.clone(), distance: b.get_face(f[0]).unwrap().sense.signed(-t[*i]) }).collect();
                    topo::offset_charts_together(&mut b, &mv, Band::linear(tol).unwrap(), tol).map_err(|e| format!("{e:?}"))?;
                    let ps = rho_h(&b);
                    let f = topo::finish(topo::Built::of(b), tol).map_err(|e| format!("FINISH {e:?}"))?;
                    vol(&f, tol).map(|(v, p)| (v, p, ps))
                });
                say(&id, "native", &{ let odd = (0..t.len()).find(|&i| t.iter().filter(|x| **x == t[i]).count() == 1); format!("{:.3e} but {odd:?} by {:.1e} more", if odd == Some(0) { t[1] } else { t[0] }, odd.map_or(0.0, |i| t[i] - t[(i + 1) % t.len()])) }, &o, eps, &want, got);
            }
            continue;
        }
        // An arc whose sagitta is within the band is stored as a straight piece: the
        // reference follows the body's own surface there.
        let mut o = o;
        for i in 0..o.c.len() {
            if let C::O { r, .. } = o.c[i] {
                let held = native.faces().any(|(k, _)| match native.face_surface(k).unwrap() {
                    geom::Surface::Torus { ring, .. } => (ring.minor_radius() - r).abs() < 1e-6 * r,
                    geom::Surface::Sphere { .. } => o.v[i][0] < 1e-12 || o.v[i + 1][0] < 1e-12,
                    _ => false,
                });
                if !held { let d = sub(o.v[i + 1], o.v[i]); let l = len(d); o.c[i] = C::L { p: o.v[i], d: [d[0] / l, d[1] / l] }; o.words += &format!("straight{i}"); }
            }
        }
        let o = o;
        for src in srcs.split(',') {
            let body = match guarded(|| match src {
                "native" => Ok(native.clone()), "step" => through_step(&native, tol),
                "moved" => native.moved(&geom_core::test_support::rigid(&pose(), tol), tol).map_err(|e| format!("GATE move {e:?}")),
                "movedstep" => through_step(&native.moved(&geom_core::test_support::rigid(&pose(), tol), tol).map_err(|e| format!("GATE move {e:?}"))?, tol),
                _ => panic!("src"),
            }) { Ok(b) => b, Err(e) => { println!("{id}|{src}|build|GATE|{}|{}", short(&e), o.words); continue } };
            if std::env::var("AT").is_ok() { eprintln!("OWN {src}\n{}", own(&body)) }
            let modes: &[&str] = if al.is_some() || cut.is_some() || src.starts_with("moved") { &["seal"] } else { &["seal", "floor", "top"] };
            for mode in modes {
                let n = o.c.len(); let mut t = vec![w; n];
                let open: Vec<FaceKey> = match *mode { "seal" => vec![], m => {
                    let i = if m == "floor" { 0 } else { n - 1 }; if m == "top" && matches!(o.c[i], C::O { .. }) { continue } t[i] = 0.0;
                    let y = if m == "floor" { 0.0 } else { o.v[n][1] };
                    match body.faces().find(|&(f, _)| matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. }) if frame.axis().y.abs() > 0.5 && (frame.origin().y - y).abs() < 1e-9)) { Some(f) => vec![f.0], None => continue }
                } };
                let want = moved(&o, &t).map(|(v, c)| { let (x, a) = turned(&v, &c, &*f1); (v0 - x, a + a0, if src.starts_with("moved") || al.is_some() || cut.is_some() { vec![] } else { v[1..v.len() - 1].to_vec() }) });
                let got = guarded(|| { let s = topo::shell_open(&body, w, &open, tol, WorkAllowance::ONE).map_err(|e| format!("{e:?}"))?; let ps = rho_h(&s.body); vol(&s.body, tol).map(|(v, p)| (v, p, ps)) });
                say(&id, src, mode, &o, eps, &want, got);
            }
        }
    }
}
