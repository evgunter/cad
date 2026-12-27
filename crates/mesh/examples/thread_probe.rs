//! Review probe: threads and springs meshed, each wall triangle searched
//! for its worst distance from the exact screw and from the fit.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs, unused)]
use core::f64::consts::{PI, TAU};
use std::collections::HashMap;
use std::time::Instant;

use geom::SweptByScrew;
use geom_core::{Point2, Point3, Tol, Vec2, Vec3};
use mesh::Mesh;
use profile::{ConstructedProfile, PlanarChain, SketchPlane, Start, ValidatedProfile, start};
use rayon::prelude::*;
use sweep::{RevolveAxis, ScrewSection, screw_sweep};
use topo::AtRestBody;

fn tol() -> Tol { Tol::witness() }
fn p2(x: f64, y: f64) -> Point2<f64> { Point2::new(x, y) }
fn axis() -> RevolveAxis<f64> { RevolveAxis { origin: p2(0.0, 0.0), dir: Vec2::new(0.0, 1.0) } }
fn outline(at: &[(f64, f64)]) -> Result<PlanarChain<f64>, String> {
    let mut path = start(p2(at[0].0, at[0].1)).line_to(p2(at[1].0, at[1].1), tol()).map_err(|e| format!("{e}"))?;
    for &(x, y) in &at[2..] { path = path.line_to(p2(x, y), tol()).map_err(|e| format!("{e}"))?; }
    Ok(path.end(tol()).map_err(|e| format!("{e}"))?.chain)
}
fn polygon(at: &[(f64, f64)], plane: SketchPlane<f64>) -> Result<ValidatedProfile<f64>, String> {
    let mut path = start(p2(at[0].0, at[0].1)).line_to(p2(at[1].0, at[1].1), tol()).map_err(|e| format!("{e}"))?;
    for &(x, y) in &at[2..] { path = path.line_to(p2(x, y), tol()).map_err(|e| format!("{e}"))?; }
    ConstructedProfile::new(plane, vec![path.line_to(Start, tol()).map_err(|e| format!("{e}"))?.into()])
        .validate(tol()).map_err(|e| format!("{e:?}"))
}
/// `(r, share of the climb)`.
fn around(sec: &[(f64, f64)], climb: f64, turns: f64) -> Result<AtRestBody<f64>, String> {
    let at: Vec<_> = sec.iter().map(|(r, h)| (*r, h * climb.abs())).collect();
    let o = outline(&at)?;
    let s = ScrewSection::Around { outline: &o, plane: SketchPlane::zx(), axis: axis() };
    Ok(screw_sweep(s, climb, turns, tol()).map_err(|e| format!("{e}"))?.body)
}
fn beside(at: &[(f64, f64)], climb: f64, turns: f64) -> Result<AtRestBody<f64>, String> {
    let p = polygon(at, SketchPlane::zx())?;
    let s = ScrewSection::Beside { profile: &p, axis: axis() };
    Ok(screw_sweep(s, climb, turns, tol()).map_err(|e| format!("{e}"))?.body)
}
fn across(at: &[(f64, f64)], c: (f64, f64), climb: f64, turns: f64) -> Result<AtRestBody<f64>, String> {
    let p = polygon(at, SketchPlane::xy())?;
    let s = ScrewSection::Across { profile: &p, at: p2(c.0, c.1) };
    Ok(screw_sweep(s, climb, turns, tol()).map_err(|e| format!("{e}"))?.body)
}
fn iso(d: f64, p: f64) -> Vec<(f64, f64)> {
    let (r, low) = (0.5 * d, 0.5 * d - 0.541_265_877 * p);
    vec![(r, 0.0), (r, 0.125), (low, 0.4375), (low, 0.6875), (r, 1.0)]
}
fn bar(round: bool, radius: f64, (from, to): (f64, f64)) -> AtRestBody<f64> {
    let plane = sweep::test_support::sketch_from_axes(Point3::new(from, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0), tol());
    let o = if round { profile::circle(p2(0.0, 0.0), radius, tol()).unwrap().loop_ } else {
        let a = radius;
        start(p2(-a, -a)).line_to(p2(a, -a), tol()).and_then(|o| o.line_to(p2(a, a), tol()))
            .and_then(|o| o.line_to(p2(-a, a), tol())).and_then(|o| o.line_to(Start, tol())).unwrap().into()
    };
    let s = ConstructedProfile::new(plane, vec![o]);
    sweep::extrude(&s.validate(tol()).unwrap(), sweep::Extrusion::straight(to - from, sweep::ExtrudeSide::Along), tol()).unwrap().body
}
enum B { A(AtRestBody<f64>), B(topo::BooleanBody<f64>) }
impl B { fn body(&self) -> &AtRestBody<f64> { match self { B::A(b) => b, B::B(b) => &b.body } } }
fn op(r: Result<topo::BooleanResult<f64>, topo::BooleanError>) -> Result<B, String> {
    match r.map_err(|e| format!("{e}"))? { topo::BooleanResult::Body(b) => Ok(B::B(b)), _ => Err("empty".into()) }
}

struct Wall<'a> { s: &'a SweptByScrew<f64>, fit: &'a geom::NurbsSurface<f64>, end: f64 }
impl Wall<'_> {
    /// `(u, h)` of a corner, by Gauss-Newton from a row of seeds.
    fn back(&self, p: Point3<f64>) -> (f64, f64, f64) {
        let h = self.s.screw.frame.height(p);
        let f = |u: f64| self.s.at(u, h) - p;
        let mut best = (f64::MAX, 0.0);
        for k in 0..=32 {
            let u = f64::from(k) / 32.0;
            let d = f(u).norm();
            if d < best.0 { best = (d, u); }
        }
        let mut u = best.1;
        for _ in 0..30 {
            let r = f(u);
            let d = (f(u + 1e-6) - f(u - 1e-6)) / 2e-6;
            let step = r.dot(d) / d.dot(d);
            u -= step;
            if step.abs() < 1e-16 { break; }
        }
        (u, h, f(u).norm())
    }
}
/// (worst off the screw, worst off the fit, worst corner)
fn worst(w: &Wall, t: [Point3<f64>; 3], n: i32) -> (f64, f64, f64) {
    let c = t.map(|p| w.back(p));
    let corner = c.iter().map(|x| x.2).fold(0.0, f64::max);
    let at = |a: f64, b: f64| {
        let k = [1.0 - a - b, a, b];
        let s = |f: &dyn Fn(usize) -> f64| (0..3).map(|i| k[i] * f(i)).sum::<f64>();
        let p = Point3::new(s(&|i| t[i].x), s(&|i| t[i].y), s(&|i| t[i].z));
        let (u, h) = (s(&|i| c[i].0), s(&|i| c[i].1));
        let d = (w.s.at(u, h) - p).norm();
        let v = (h / w.s.rise * w.end).clamp(0.0, w.end);
        (d, (w.fit.eval(u.clamp(0.0, 1.0), v) - p).norm())
    };
    let (mut m, mut mf, mut arg) = (0.0f64, 0.0f64, (0.0, 0.0));
    for i in 0..=n { for j in 0..=(n - i) {
        let (a, b) = (f64::from(i) / f64::from(n), f64::from(j) / f64::from(n));
        let (d, f) = at(a, b);
        if d > m { m = d; arg = (a, b); }
        mf = mf.max(f);
    } }
    let mut h = 1.0 / f64::from(n);
    while h > 1e-3 {
        let mut moved = false;
        for (x, y) in [(h, 0.0), (-h, 0.0), (0.0, h), (0.0, -h), (h, -h), (-h, h)] {
            let (a, b) = (arg.0 + x, arg.1 + y);
            if a < 0.0 || b < 0.0 || a + b > 1.0 { continue; }
            let (d, f) = at(a, b);
            mf = mf.max(f);
            if d > m { m = d; arg = (a, b); moved = true; }
        }
        if !moved { h *= 0.5; }
    }
    (m, mf, corner)
}
fn report(what: &str, body: &AtRestBody<f64>, delta: f64, deep: bool) {
    let t0 = Instant::now();
    let mesh = match mesh::tessellate(body, delta, tol()) {
        Ok(m) => m,
        Err(e) => { println!("{what} | {delta:e} | REFUSED {} | {:.0?}", format!("{e}").chars().take(170).collect::<String>(), t0.elapsed()); return; }
    };
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    let n: usize = mesh.patches.iter().map(|p| p.triangles.len()).sum();
    let mut flags = Vec::new();
    if let Err(e) = mesh::validate::check_mesh(&mesh) { flags.push(format!("OPEN {e:?}")); }
    if let Err(e) = mesh::validate::check_winding(&mesh) { flags.push(format!("WINDING {e:?}")); }
    let (mut m, mut mf, mut mc, mut ang, mut tris, mut walls) = (0.0f64, 0.0f64, 0.0f64, 180.0f64, 0usize, 0);
    for p in &mesh.patches {
        let s = body.face_surface(p.face).unwrap();
        let Some(sw) = s.screw() else { continue };
        walls += 1;
        let fit = s.approx().unwrap().fit();
        let w = Wall { s: sw, fit, end: fit.knot_values_v().domain().1 };
        let line = matches!(sw.curve, geom::Curve3::Line(_));
        let cap = if deep { 4000 } else { 600 };
        let stride = (p.triangles.len() / cap).max(1);
        tris += p.triangles.len();
        let got = p.triangles.par_iter().enumerate().map(|(i, t)| {
            let at = t.map(|i| mesh.positions[i as usize]);
            let a = (0..3).map(|k| { let (x, y) = (at[(k + 1) % 3] - at[k], at[(k + 2) % 3] - at[k]); x.cross(y).norm().atan2(x.dot(y)).to_degrees() }).fold(180.0, f64::min);
            let a = if line { a } else { 180.0 };
            if i % stride != 0 { return (0.0, 0.0, 0.0, a); }
            let (x, y, z) = worst(&w, at, 8);
            (x, y, z, a)
        }).reduce(|| (0.0, 0.0, 0.0, 180.0f64), |a, b| (a.0.max(b.0), a.1.max(b.1), a.2.max(b.2), a.3.min(b.3)));
        m = m.max(got.0); mf = mf.max(got.1); mc = mc.max(got.2); ang = ang.min(got.3);
    }
    if m > delta || mf > delta { flags.push("OVER".into()); }
    if n < 40_000 { if let Err(e) = mesh::read_bounds(&mesh) { flags.push(format!("BOUNDS {:?}", e.failure)); } }
    let vol = mesh::validate::signed_volume(&mesh);
    println!("{what} | {delta:e} | {n} tris, {walls} walls {tris} | screw {:.3}δ fit {:.3}δ corner {mc:.1e} | least {ang:.2}° | vol {vol:.9e} | {ms:.0} ms | {}", m / delta, mf / delta, flags.join("; "));
}
fn vol(what: &str, body: &AtRestBody<f64>) {
    let r = topo::test_support::resolution((1024.0 * tol().eps()).max(1e-6));
    match topo::mass_properties(body, tol(), r) {
        Ok(m) => { let e = m.enclosure; println!("{what} | certified volume {:.9e} ± {:.1e}", e.volume, e.volume_pad) }
        Err(e) => println!("{what} | no volume {e}"),
    }
}
fn go(what: &str, b: Result<B, String>, deltas: &[f64], volume: bool) {
    match b {
        Err(e) => println!("{what} | NOT BUILT {}", e.chars().take(200).collect::<String>()),
        Ok(b) => { if volume { vol(what, b.body()); } for &d in deltas { report(what, b.body(), d, false); } }
    }
}
fn main() {
    let which = std::env::args().nth(1).unwrap();
    println!("== {which} at eps {:e}", tol().eps());
    let mm = 1e-3;
    let std = [1e-3, 3e-4, 1e-4, 1e-5, 1e-6];
    let m6 = iso(6.0 * mm, mm);
    match which.as_str() {
        "iso" => {
            for (d, p) in [(1.6, 0.35), (2.0, 0.4), (3.0, 0.5), (4.0, 0.7), (5.0, 0.8), (6.0, 1.0), (8.0, 1.25), (10.0, 1.5), (12.0, 1.75), (16.0, 2.0), (20.0, 2.5), (24.0, 3.0), (30.0, 3.5), (36.0, 4.0), (42.0, 4.5), (48.0, 5.0), (56.0, 5.5), (64.0, 6.0), (8.0, 1.0), (10.0, 1.0), (20.0, 1.5), (64.0, 1.0)] {
                for hand in [1.0, -1.0] {
                    let t = if hand > 0.0 { 1.37 } else { 2.0 };
                    go(&format!("M{d}x{p} hand {hand} {t}"), around(&iso(d * mm, p * mm), hand * p * mm, t).map(B::A), &[1e-4, 1e-5], false);
                }
            }
        }
        "forms" => {
            let r = 5.0 * mm;
            let forms: Vec<(&str, Vec<(f64, f64)>)> = vec![
                ("square", vec![(r, 0.0), (r, 0.5), (0.8 * r, 0.5), (0.8 * r, 1.0), (r, 1.0)]),
                ("buttress", vec![(r, 0.0), (r, 0.1), (0.8 * r, 0.15), (0.8 * r, 0.4), (r, 1.0)]),
                ("trapezoid", vec![(r, 0.0), (r, 0.366), (0.75 * r, 0.5), (0.75 * r, 0.866), (r, 1.0)]),
                ("nearly square flank", vec![(r, 0.0), (r, 0.5), (0.8 * r, 0.5001), (0.8 * r, 0.9999), (r, 1.0)]),
                ("undercut", vec![(r, 0.0), (r, 0.6), (0.85 * r, 0.5), (0.85 * r, 0.9), (r, 1.0)]),
                ("shallow", vec![(r, 0.0), (0.999 * r, 0.5), (r, 1.0)]),
                ("two starts", vec![(r, 0.0), (r, 0.06), (0.9 * r, 0.22), (0.9 * r, 0.34), (r, 0.5), (r, 0.56), (0.9 * r, 0.72), (0.9 * r, 0.84), (r, 1.0)]),
                ("near the axis", vec![(r, 0.0), (0.02 * r, 0.5), (r, 1.0)]),
            ];
            for (n, f) in &forms { for climb in [2.0 * mm, -2.0 * mm, 24.0 * mm, -0.7 * mm, 200.0 * mm] {
                go(&format!("{n} climb {climb:e}"), around(f, climb, 1.3).map(B::A), &[1e-3, 1e-4, 1e-5], climb == 2.0 * mm);
            } }
        }
        "coils" => {
            let sq = |x: f64, w: f64, h: f64| vec![(x - w, -h), (x + w, -h), (x + w, h), (x - w, h)];
            for (x, w, h, c, t) in [(5.0, 0.5, 0.5, 2.0, 2.2), (500.0, 0.5, 0.5, 2.0, 1.1), (500.0, 0.5, 0.5, 400.0, 0.4), (5.0, 0.5, 0.5, 500.0, 0.3), (1.0, 0.999, 0.4, 3.0, 1.4), (5.0, 2.0, 0.01, 1.0, 2.0), (5.0, 0.01, 0.3, 1.0, 2.0)] {
                go(&format!("coil at {x} of {w}x{h} climb {c}"), beside(&sq(x * mm, w * mm, h * mm), c * mm, t).map(B::A), &[1e-3, 1e-4, 1e-5, 1e-6], true);
            }
            for (c, name) in [((0.0, 0.0), "about its middle"), ((1.0, 1.0), "about its corner"), ((0.5, 1.0), "about its side"), ((9.0, 3.0), "off it")] {
                for climb in [3.0, -40.0] {
                    go(&format!("bar {name} climb {climb}"), across(&[(-mm, -mm), (mm, -mm), (mm, mm), (-mm, mm)], (c.0 * mm, c.1 * mm), climb * mm, 0.7).map(B::A), &[1e-3, 1e-4, 1e-5, 1e-6], true);
                }
            }
        }
        "decades" => {
            let eps = tol().eps();
            for (n, climb) in [("M6", mm), ("steep", 12.0 * mm)] {
                go(&format!("{n} decades"), around(&m6, climb, 1.0).map(B::A), &[1e-1, 1e-2, 3e-3, 1e-3, 3e-4, 1e-4, 3e-5, 1e-5, 3e-6, 1e-6, 3e-7, 1e-7], true);
                go(&format!("{n} by eps"), around(&m6, climb, 0.1).map(B::A), &[3e4 * eps, 1e3 * eps, 100.0 * eps, 10.0 * eps, 5.0 * eps, 2.0 * eps, 1.0 * eps, 0.7 * eps, 0.5 * eps, 0.4 * eps, 0.3 * eps, 0.2 * eps, 0.1 * eps].into_iter().filter(|d| *d > 1e-8).collect::<Vec<_>>(), false);
            }
        }
        "epsfloor" => {
            let eps = tol().eps();
            let b = around(&m6, mm, 0.004).map(B::A);
            if let Ok(b) = &b { for (_, f) in b.body().faces() { } 
                for fk in b.body().faces().map(|x| x.0) { let s = b.body().face_surface(fk).unwrap(); if s.screw().is_some() { let a = s.approx().unwrap(); if let Ok(c) = geom_brep::certify_screw(a.description(), a.fit(), a.window(), tol()) { println!("stray {:.3e} = {:.3} eps", c.hull_sup, c.hull_sup / eps); } } } }
            go("sliver by eps", b, &[1000.0 * eps, 100.0 * eps, 10.0 * eps, 3.0 * eps, eps, 0.7 * eps, 0.6 * eps, 0.5 * eps, 0.45 * eps, 0.4 * eps, 0.35 * eps, 0.3 * eps, 0.25 * eps, 0.2 * eps, 0.1 * eps], false);
        }
        "cuts" => {
            for climb in [mm, -mm] {
                for (a, b) in [(0.6, 1.6), (0.5, 1.5), (0.25, 0.7501), (0.637, 0.638), (1.0, 2.0), (0.9999, 1.0003), (0.3, 1.9999)] {
                    let tap = || around(&m6, climb, 2.2).unwrap();
                    let c = (a * mm, b * mm);
                    go(&format!("plate {a}..{b} {climb:e}"), op(topo::subtract(&bar(false, 5e-3, c), &tap(), tol())), &[1e-3, 1e-4, 1e-5], climb > 0.0);
                    go(&format!("die {a}..{b} {climb:e}"), op(topo::subtract(&bar(true, 4e-3, c), &tap(), tol())), &[1e-4, 1e-5], false);
                    go(&format!("common {a}..{b} {climb:e}"), op(topo::intersect(&tap(), &bar(true, 4e-3, c), tol())), &[1e-3, 1e-4, 1e-5], climb > 0.0);
                }
                go(&format!("stud {climb:e}"), op(topo::union(&bar(true, 3.5e-3, (-2e-3, 0.0)), &around(&m6, climb, 1.37).unwrap(), tol())), &[1e-3, 1e-4, 1e-5], true);
                go(&format!("shank below {climb:e}"), op(topo::union(&bar(true, 2.0e-3, (-2e-3, 0.0)), &around(&m6, climb, 1.37).unwrap(), tol())), &[1e-3, 1e-4, 1e-5], true);
                go(&format!("turned down {climb:e}"), op(topo::intersect(&around(&m6, climb, 1.37).unwrap(), &bar(true, 2.8e-3, (0.0, 1.2e-3)), tol())), &[1e-4], true);
            }
        }
        "slivers" => {
            for h in [1e-1, 1e-2, 1e-3, 1e-4, 1e-5] {
                go(&format!("rod {h} turn"), around(&m6, mm, h).map(B::A), &[1e-3, 1e-4, 1e-5, 1e-6, 1e-7], false);
            }
            for x in [1e-2, 1e-3, 1e-4, 1e-5] {
                let r = 3.0 * mm;
                go(&format!("crest {x} wide"), around(&[(r, 0.0), (r, x), (0.8 * r, 0.5), (r, 1.0)], mm, 1.2).map(B::A), &[1e-3, 1e-4, 1e-5, 1e-6], false);
                go(&format!("step {x} deep"), around(&[(r, 0.0), (r, 0.5), (r * (1.0 - x), 0.5), (r * (1.0 - x), 1.0), (r, 1.0)], mm, 1.2).map(B::A), &[1e-3, 1e-4, 1e-5, 1e-6], false);
            }
        }
        // A wide coil whose fit spends its share of ε, at δ about twice the stray.
        "charge" => {
            for (x, w, climb, t) in [(0.5, 2e-3, 0.02, 0.03), (0.5, 2e-3, 0.02, 0.12), (2.0, 5e-3, 1.0, 0.004), (0.05, 2e-3, 0.02, 0.1)] {
                let b = match beside(&[(x - w, -w), (x + w, -w * 0.5), (x + w, w), (x - w, w)], climb, t) { Ok(b) => b, Err(e) => { println!("coil at {x} | NOT BUILT {}", &e[..150.min(e.len())]); continue; } };
                let mut stray = 0.0f64;
                for (fk, _) in b.faces() { let s = b.face_surface(fk).unwrap(); if s.screw().is_some() { let a = s.approx().unwrap(); if let Ok(c) = geom_brep::certify_screw(a.description(), a.fit(), a.window(), tol()) { stray = stray.max(c.hull_sup); } } }
                println!("coil at {x}: stray {stray:.3e} = {:.3} eps", stray / tol().eps());
                for k in [100.0, 20.0, 8.0, 4.0, 3.0, 2.5, 2.2, 2.05, 1.9, 1.5, 1.0, 0.5] { report(&format!("coil at {x} turns {t}, {k} strays"), &b, k * stray, false); }
            }
        }
        // One rod: a list of `r:h` in mm and shares of the climb, the climb, the turns, then tolerances.
        "one" => {
            let a: Vec<String> = std::env::args().skip(2).collect();
            let sec: Vec<(f64, f64)> = a[0].split(',').map(|x| { let (r, h) = x.split_once(':').unwrap(); (r.parse::<f64>().unwrap() * mm, h.parse().unwrap()) }).collect();
            let (c, t): (f64, f64) = (a[1].parse().unwrap(), a[2].parse().unwrap());
            let ds: Vec<f64> = a[3..].iter().map(|x| x.parse().unwrap()).collect();
            go(&format!("{} climb {c} mm, {t} turns", a[0]), around(&sec, c * mm, t).map(B::A), &ds, false);
        }
        "moved" => {
            let point = Point3::new(0.1, -0.2, 0.4);
            let across = topo::Reflection::across(point, Vec3::new(1.0, 2.0, 3.0), tol()).unwrap();
            let motion = geom_core::RigidMotion::squared(point, Vec3::new(2.0, -1.0, 2.0), Vec3::new(1.0, 1.0, 0.0));
            for (n, climb) in [("M6", mm), ("M6 left", -mm), ("steep", 12.0 * mm)] {
                let rod = around(&m6, climb, 1.37).unwrap();
                let moved = topo::test_support::finished("moved", topo::transform_rigid(&rod, &motion).unwrap(), tol());
                let mirrored = topo::test_support::finished("mirrored", topo::mirror_body(&rod, &across, tol()).unwrap(), tol());
                for (w, b) in [("still", &rod), ("moved", &moved), ("mirrored", &mirrored)] {
                    for d in [1e-3, 1e-4, 1e-5] { report(&format!("{n} {w}"), b, d, true); }
                }
            }
        }
        "cost" => {
            for (n, t, ds) in [("1 turn", 1.0, vec![3e-3, 1e-3, 3e-4, 1e-4, 3e-5, 1e-5, 3e-6, 1e-6]), ("20 turns", 20.0, vec![1e-4, 1e-5]), ("100 turns", 100.0, vec![1e-3, 1e-4])] {
                let b = around(&m6, mm, t).unwrap();
                for d in ds {
                    let mut best = f64::MAX; let mut n2 = 0;
                    for _ in 0..3 { let t0 = Instant::now(); let m = mesh::tessellate(&b, d, tol()).unwrap(); best = best.min(t0.elapsed().as_secs_f64() * 1e3); n2 = m.patches.iter().map(|p| p.triangles.len()).sum(); }
                    println!("{n} | {d:e} | {n2} tris | {best:.1} ms");
                }
            }
            for (n, b) in [("cylinder", bar(true, 3e-3, (0.0, 1e-2))), ("block", bar(false, 3e-3, (0.0, 1e-2)))] { for d in [1e-4, 1e-6, 1e-8] {
                let mut best = f64::MAX; let mut n2 = 0;
                for _ in 0..9 { let t0 = Instant::now(); let m = mesh::tessellate(&b, d, tol()).unwrap(); best = best.min(t0.elapsed().as_secs_f64() * 1e3); n2 = m.patches.iter().map(|p| p.triangles.len()).sum(); }
                println!("{n} | {d:e} | {n2} tris | {best:.2} ms");
            } }
        }
        _ => panic!("which"),
    }
}
