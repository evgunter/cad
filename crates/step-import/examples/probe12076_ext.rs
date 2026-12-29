//! Review probe for PR 12076: random turned outlines, shelled (or offset by
//! unlike moves), against a closed form of the reviewer's own.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction, missing_docs)]
use core::f64::consts::{PI, TAU};
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec2, Vec3, WorkAllowance};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use step_export::{StepOptions, step_string};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::{Extrusion, ExtrudeSide};
use topo::{AtRestBody, FaceKey, FinishedBody};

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
            let hd = o.c[i].heading(x); add(mid, hd, -t[i] * (o.crease[i] / 2.0).tan())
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
fn short(s: &str) -> String { s.replace('\n', " ").replace('|', "/").chars().take(330).collect() }

fn guarded<R>(f: impl FnOnce() -> Result<R, String>) -> Result<R, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|e| Err(format!("PANIC {}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default())))
}


/// A closed loop's moved corners.
fn closed(v: &[P], c: &[C], crease: &[f64], t: &[f64]) -> Result<(Vec<P>, Vec<C>), String> {
    let n = c.len(); let mut q = vec![];
    for i in 0..n { q.push(c[i].moved(t[i]).ok_or(format!("used-up {i}"))?) }
    let mut w = vec![];
    for i in 0..n {
        let j = (i + n - 1) % n; let x = v[i]; let (a, b) = (q[j].image(x), q[i].image(x));
        let turn = cross(q[j].heading(a), q[i].heading(b)).abs(); let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        let guess = mid; let _ = crease;
        w.push(if (t[i] - t[j]).abs() < 1e-15 && turn < 1e-6 { guess } else {
            meets(q[j], q[i]).into_iter().min_by(|a, b| len(sub(*a, x)).total_cmp(&len(sub(*b, x)))).ok_or(format!("part {i}"))? });
    }
    for i in 0..n { if let C::L { d, .. } = q[i] { if dot(sub(w[(i + 1) % n], w[i]), d) <= 0.0 { return Err(format!("inverted {i}")) } } }
    w.push(w[0]); Ok((w, q))
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (from, to) = (a[1].parse::<u64>().unwrap(), a[2].parse::<u64>().unwrap());
    std::panic::set_hook(Box::new(|_| {}));
    let tol = Tol::witness(); let eps = tol.eps();
    for k in from..to {
        let mut g = Rng(k.wrapping_mul(0x1234_5678_9ABC_DEF1) ^ 77);
        let (x, y, h, w) = (g.r(0.6, 1.5), g.r(0.6, 1.5), g.r(0.3, 0.8), g.r(0.02, 0.07)); let w = std::env::var("WALL").map_or(w, |x| x.parse().unwrap());
        let r = if g.b(0.3) { w * (1.0 + g.l(-6.0, -0.5)) } else { g.r(0.1, 0.45) };
        let mut cr = || if g.b(0.35) { 0.0 } else { (if g.b(0.5) { 1.0 } else { -1.0 }) * g.l(-13.0, -2.0) };
        let (c1, c2) = (cr(), cr()); let concave = g.b(0.4); let spin = g.r(0.0, TAU);
        // straight, one arc with a crease at each end, and square corners
        let mut v: Vec<P> = vec![[0.0, 0.0]]; let mut hd = 0.0; let mut c = vec![]; let mut b = vec![]; let mut cs = vec![0.0];
        let mut line = |v: &mut Vec<P>, c: &mut Vec<C>, b: &mut Vec<f64>, hd: f64, l: f64| { let p = *v.last().unwrap(); c.push(C::L { p, d: dir(hd) }); b.push(0.0); v.push(add(p, dir(hd), l)); };
        let mut arc = |v: &mut Vec<P>, c: &mut Vec<C>, b: &mut Vec<f64>, hd: &mut f64, r: f64, t: f64| { let p = *v.last().unwrap(); let s = t.signum(); let o = add(p, left(dir(*hd)), s * r); *hd += t; c.push(C::O { c: o, r, s }); b.push((t / 4.0).tan()); v.push(add(o, left(dir(*hd)), -s * r)); };
        line(&mut v, &mut c, &mut b, hd, x);
        if concave { hd += PI / 2.0; cs.push(0.0); line(&mut v, &mut c, &mut b, hd, 0.3); hd += PI / 2.0; cs.push(0.0); line(&mut v, &mut c, &mut b, hd, 0.12);
            hd += c1; cs.push(c1); arc(&mut v, &mut c, &mut b, &mut hd, r, -PI / 2.0 - c1 - c2); hd += c2; cs.push(c2); line(&mut v, &mut c, &mut b, hd, y);
        } else { hd += c1; cs.push(c1); arc(&mut v, &mut c, &mut b, &mut hd, r, PI / 2.0 - c1 - c2); hd += c2; cs.push(c2); line(&mut v, &mut c, &mut b, hd, y); }
        let p = *v.last().unwrap(); cs.push(0.0); if p[0] < 0.2 { continue }
        c.push(C::L { p, d: [-1.0, 0.0] }); b.push(0.0); v.push([0.0, p[1]]); cs.push(0.0); c.push(C::L { p: [0.0, p[1]], d: [0.0, -1.0] }); b.push(0.0);
        // turned in the sketch, so that no wall stands on a coordinate
        let rot = |p: P| -> P { let (s, q) = spin.sin_cos(); [q * p[0] - s * p[1], s * p[0] + q * p[1]] };
        let n = c.len();
        let words = format!("x{x:.3} y{y:.3} r{r:.4e} w{w:.4} c1 {c1:.1e} c2 {c2:.1e} concave {concave} spin {spin:.3}");
        let native = guarded(|| {
            let chain = (0..n).map(|i| { let q = rot(v[i]); (Point2::new(q[0], q[1]), b[i]) }).collect();
            let p = Profile::new(SketchPlane::xy(), vec![bulge_loop(chain)]).validate(tol).map_err(|e| format!("GATE profile {e:?}"))?;
            let e = sweep::extrude(&p, Extrusion::straight(h, ExtrudeSide::Along), tol).map_err(|e| format!("GATE extrude {e:?}"))?;
            topo::finish(topo::Built::of(e.body.into_body()), tol).map_err(|e| format!("GATE finish {e:?}"))
        });
        let native = match native { Ok(b) => b, Err(e) => { println!("ext{k}|native|build|GATE|{}|{words}", short(&e)); continue } };
        let mut vc = v.clone(); vc.push(v[0]);
        let id = |x: f64| x; let (a0, l0) = turned(&vc, &c, &id); let _ = l0;
        let corners: Vec<P> = closed(&v, &c, &cs, &vec![w; n]).map(|q| q.0).unwrap_or_default();
        let want = closed(&v, &c, &cs, &vec![w; n]).map(|(q, z)| turned(&q, &z, &id).0);
        for src in ["native", "step", "moved"] {
            let body = match guarded(|| match src { "native" => Ok(native.clone()), "step" => through_step(&native, tol),
                _ => native.moved(&geom_core::test_support::rigid(&pose(), tol), tol).map_err(|e| format!("GATE move {e:?}")) }) { Ok(b) => b, Err(e) => { println!("ext{k}|{src}|build|GATE|{}|{words}", short(&e)); continue } };
            for mode in ["seal", "cap"] {
                if src == "moved" && mode == "cap" { continue }
                let open: Vec<FaceKey> = if mode == "seal" { vec![] } else { body.faces().filter(|&(f, _)| matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. }) if frame.axis().z.abs() > 0.5 && (frame.origin().z - h).abs() < 1e-9)).map(|f| f.0).collect() };
                let got = guarded(|| { let s = topo::shell_open(&body, w, &open, tol, WorkAllowance::ONE).map_err(|e| format!("{e:?}"))?; let ps: Vec<P> = s.body.vertex_points().map(|(_, p)| { let (s, q) = spin.sin_cos(); [q * p.x + s * p.y, -s * p.x + q * p.y] }).collect(); vol(&s.body, tol).map(|(v, p)| (v, p, ps)) });
                let hh = if mode == "seal" { h - 2.0 * w } else { h - w };
                let (kind, note) = match (&got, &want) {
                    (Ok((v, pad, ps)), Ok(q)) => { let far = if src == "moved" { 0.0 } else { corners.iter().map(|c| ps.iter().map(|p| len(sub(*p, *c))).fold(f64::MAX, f64::min)).fold(0.0, f64::max) }; let t = a0 * h - q * hh; let d = (v - t).abs(); (if far > 1e-8 { "CORNER" } else if d <= pad + 1e-11 + eps * 12.0 { "OK" } else { "WRONG" }, format!("dv {d:.2e} corner {far:.2e} pad {pad:.1e} vol {v:.15e}")) }
                    (Ok((v, ..)), Err(e)) => ("UNEXPECTED", format!("built {v} where {e}")),
                    (Err(e), Ok(_)) => ("REFUSED", short(e)), (Err(e), Err(w)) => ("rightly", format!("{w}: {}", short(e))),
                };
                println!("ext{k}|{src}|{mode}|{kind}|{note}|{words}");
            }
        }
    }
}
