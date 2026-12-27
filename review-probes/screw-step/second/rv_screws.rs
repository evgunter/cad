//! Review probe: screws out to a file and back. Args: case names.
#![allow(clippy::all, clippy::pedantic, warnings)]
use geom_core::{Point2, Point3, Tol, Vec2, Vec3};
use profile::{ConstructedProfile, SketchPlane, Start, start};
use step_import::{ImportOptions, StepImport, import_step};
use std::f64::consts::{PI, TAU};
use sweep::{RevolveAxis, ScrewSection, screw_sweep};
use topo::AtRestBody;

fn tol() -> Tol { Tol::witness() }
fn p2(x: f64, y: f64) -> Point2<f64> { Point2::new(x, y) }
fn axis(x: f64) -> RevolveAxis<f64> { RevolveAxis { origin: p2(x, 0.0), dir: Vec2::new(0.0, 1.0) } }

fn poly(at: &[(f64, f64)], plane: SketchPlane<f64>) -> profile::ValidatedProfile<f64> {
    let mut path = start(p2(at[0].0, at[0].1)).line_to(p2(at[1].0, at[1].1), tol()).unwrap();
    for &(x, y) in &at[2..] { path = path.line_to(p2(x, y), tol()).unwrap(); }
    ConstructedProfile::new(plane, vec![path.line_to(Start, tol()).unwrap().into()]).validate(tol()).unwrap()
}
fn plane(leaning: bool, spin: f64) -> SketchPlane<f64> {
    if leaning { sweep::test_support::sketch_from_axes(Point3::new(0.11, -0.07, 0.05), Vec3::new(2.0, 1.0, -2.0), Vec3::new(1.0, 2.0, 2.0), tol()) }
    else if spin != 0.0 { let (s, c) = spin.sin_cos(); sweep::test_support::sketch_from_axes(Point3::new(0.0, 0.0, 0.0), Vec3::new(c, s, 0.0), Vec3::new(0.0, 0.0, 1.0), tol()) }
    else { SketchPlane::zx() }
}
/// Area and centroid distance from the axis.
fn pappus(at: &[(f64, f64)]) -> (f64, f64) {
    let (mut a, mut cx) = (0.0, 0.0);
    for i in 0..at.len() { let (p, q) = (at[i], at[(i + 1) % at.len()]); let c = p.0 * q.1 - q.0 * p.1; a += c / 2.0; cx += (p.0 + q.0) * c / 6.0; }
    (a.abs(), (cx / a).abs())
}
fn spring(at: &[(f64, f64)], climb: f64, turns: f64, pl: SketchPlane<f64>) -> (AtRestBody<f64>, f64) {
    let prof = poly(at, pl);
    let (a, r) = pappus(at);
    (screw_sweep(ScrewSection::Beside { profile: &prof, axis: axis(0.0) }, climb, turns, tol()).unwrap_or_else(|e| panic!("sweep: {e}")).body, a * TAU * r * turns)
}
fn rod(climb: f64, turns: f64, pl: SketchPlane<f64>, slide: f64) -> (AtRestBody<f64>, f64) {
    let (crest, root, pi) = (3e-3, 3e-3 - 0.541e-3, climb.abs());
    let p = |r: f64, h: f64| p2(r, (h + slide) * pi);
    let o = start(p(crest, 0.0)).line_to(p(crest, 0.125), tol()).unwrap().line_to(p(root, 0.4375), tol()).unwrap().line_to(p(root, 0.6875), tol()).unwrap().line_to(p(crest, 1.0), tol()).unwrap().end(tol()).unwrap().chain;
    let fl = PI * 0.3125 * (crest * crest + crest * root + root * root) / 3.0;
    let v = pi * (PI * (0.125 * crest * crest + 0.25 * root * root) + 2.0 * fl);
    (screw_sweep(ScrewSection::Around { outline: &o, plane: pl, axis: axis(0.0) }, climb, turns, tol()).unwrap_or_else(|e| panic!("sweep: {e}")).body, v * turns)
}

fn main() {
    let sq = |x: f64, w: f64, h: f64| vec![(x - w, -h), (x + w, -h), (x + w, h), (x - w, h)];
    for case in std::env::args().skip(1) {
        let t0 = std::time::Instant::now();
        let n = 0.5e-3;
        if let Some(path) = case.strip_prefix("file:") {
            let text = std::fs::read_to_string(path).unwrap();
            let line = match import_step(&text, &ImportOptions::default(), tol()) {
                Ok(StepImport::Solid { body, .. }) => {
                    let m = topo::mass_properties(&body, tol(), topo::test_support::resolution((1024.0 * tol().eps()).max(1e-6))).map(|m| m.enclosure).map(|e| (e.volume, e.volume_pad)).map_err(|e| format!("{e:?}").chars().take(160).collect::<String>());
                    let mut kinds = std::collections::BTreeMap::new();
                    for (k, _) in body.faces() { *kinds.entry(format!("{:?}", body.face_surface(k).unwrap().kind())).or_insert(0) += 1; }
                    let dev = std::env::var("RV_DEV").ok().and_then(|s| s.parse().ok()).unwrap_or(1e-3);
                    let mesh = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| mesh::tessellate(&body, dev, tol()))) { Err(_) => "mesh PANIC".to_string(), Ok(Err(e)) => format!("mesh refused {}", format!("{e:?}").chars().take(160).collect::<String>()),
                        Ok(Ok(m)) => format!("mesh {:?} vol {:.6e}", mesh::validate::check_mesh(&m).map_err(|e| format!("{e:?}").chars().take(120).collect::<String>()), mesh::validate::signed_volume(&m)) };
                    format!("cells {:?} {kinds:?} volume {m:?} {mesh}", [body.solids().count(), body.faces().count(), body.edges().count(), body.vertices().count()]) }
                Ok(_) => "no solid".into(), Err(e) => format!("REFUSED {}", e.render().chars().take(420).collect::<String>()) };
            println!("FILE {path}: {line}, {:.1} s", t0.elapsed().as_secs_f64());
            continue;
        }
        let (body, want) = match case.as_str() {
            "rod1rh" => rod(1e-3, 1.0, plane(false, 0.0), 0.0),
            "rod2lh" => rod(-1e-3, 2.0, plane(false, 0.0), 0.0),
            "rod3rh" => rod(1e-3, 3.0, plane(false, 0.0), 0.3),
            "rod2lean" => rod(1e-3, 2.0, plane(true, 0.0), 0.0),
            "rod2spin" => rod(1e-3, 2.0, plane(false, 1.234567), 0.17),
            "rodhair" => rod(-1e-3, 1.0 + 1e-6, plane(false, 0.7), 0.0),
            "rodhair2" => rod(1e-3, 1.0 + 1e-7, plane(false, 0.0), 0.0),
            "rodhair3" => rod(1e-3, 1.0 + 3e-8, plane(false, 0.0), 0.0),
            "spring2rh" => spring(&sq(5e-3, n, n), 2e-3, 2.0, plane(false, 0.0)),
            "spring3lh" => spring(&sq(5e-3, n, n), -2e-3, 3.0, plane(false, 0.0)),
            "taper2" => spring(&[(4.5e-3, -0.5e-3), (5.7e-3, -0.2e-3), (5.7e-3, 0.3e-3), (4.5e-3, 0.45e-3)], 2e-3, 2.0, plane(false, 0.0)),
            "offset2" => spring(&[(4.5e-3, 1.1e-3), (5.7e-3, 1.4e-3), (5.2e-3, 2.1e-3)], -2e-3, 2.0, plane(true, 0.0)),
            "springhair" => spring(&sq(5e-3, n, n), 2e-3, 1.0 + 1e-6, plane(false, 2.2)),
            "wire" | "wire2" => {
                let turns = if case == "wire" { 1.0 } else { 2.0 };
                let w = ConstructedProfile::new(plane(false, 0.0), vec![profile::circle(p2(5e-3, 0.0), 0.5e-3, tol()).unwrap().loop_]).validate(tol()).unwrap();
                (screw_sweep(ScrewSection::Beside { profile: &w, axis: axis(0.0) }, 2e-3, turns, tol()).unwrap().body, PI * 0.25e-6 * TAU * 5e-3 * turns)
            }
            "bar" => { // a twisted bar over a whole turn and a half
                let w = poly(&[(-1e-3, -1e-3), (1e-3, -1e-3), (1e-3, 1e-3), (-1e-3, 1e-3)], SketchPlane::xy());
                (screw_sweep(ScrewSection::Across { profile: &w, at: p2(0.3e-3, 0.1e-3) }, 2e-2, 2.0, tol()).unwrap().body, 4e-6 * 4e-2)
            }
            "two" => {
                let (a, va) = spring(&sq(5e-3, n, n), 2e-3, 2.0, plane(false, 0.0));
                let (b, vb) = rod(1e-3, 2.0, plane(false, 0.0), 0.0);
                // zx: axis along x. The rod stands inside the spring, apart from it.
                let u = topo::union(&a, &b, tol()).unwrap_or_else(|e| panic!("two: {e:?}"));
                (u.body().unwrap().body.clone(), va + vb)
            }
            other => panic!("no case {other}"),
        };
        let cells = |b: &AtRestBody<f64>| [b.solids().count(), b.faces().count(), b.edges().count(), b.vertices().count()];
        let vol = |b: &AtRestBody<f64>| topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())).map(|m| m.enclosure).map(|e| (e.volume, e.volume_pad)).unwrap();
        let built = t0.elapsed().as_secs_f64();
        let text = step_export::step_string(&body, &step_export::StepOptions::default(), tol()).unwrap();
        if let Ok(dir) = std::env::var("RV_SAVE") { std::fs::write(format!("{dir}/{case}.step"), &text).unwrap(); println!("SAVED {case} {} bytes want {want:.9e}", text.len()); continue; }
        let t1 = std::time::Instant::now();
        let got = import_step(&text, &ImportOptions::default(), tol());
        let took = t1.elapsed().as_secs_f64();
        match got {
            Ok(StepImport::Solid { body: back, .. }) => {
                let (v, pad) = vol(&back);
                let mesh = mesh::tessellate(&back, 1e-5, tol());
                let (m, mv) = match &mesh { Ok(m) => (format!("{:?}", mesh::validate::check_mesh(m).map_err(|e| format!("{e:?}"))), mesh::validate::signed_volume(m)), Err(e) => (format!("{e:?}").chars().take(200).collect(), f64::NAN) };
                // a block clean across the axis, off every vertex
                let (lo, hi) = back.vertex_points().map(|(_, p)| p).fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(l, h), p| { let p = p.to_array(); (std::array::from_fn(|k| l[k].min(p[k])), std::array::from_fn(|k| h[k].max(p[k]))) });
                let c: [f64; 3] = std::array::from_fn(|k| 0.5 * (lo[k] + hi[k]));
                let ask = std::env::var("RV_BOOL").is_ok();
                println!("PRE {case}: imported {took:.1} s, cells {:?} -> {:?}, volume {v:.9e} pad {pad:.1e} rel {:.2e}, mesh {m}", cells(&body), cells(&back), v / want - 1.0);
                let boolean = if ask {
                    let t2 = std::time::Instant::now();
                    let s = if case.contains("bar") { [0.0113e-3, 0.0, 0.5e-3] } else { [0.21e-3, 0.0, 0.0] };
                    if std::env::var("RV_BOOL").as_deref() == Ok("2") {
                        // a notch in a square spring's outer wall, half a turn round
                        let cx = 1e-3; let (y0, y1) = (-0.13e-3, 0.17e-3);
                        let brick = topo::finish(topo::Built::of(topo::test_support::brick::<f64>((cx - 1e-4, cx + 1e-4), (y0, y1), (-6e-3, -5.2e-3), tol())), tol()).unwrap();
                        let rr = 5.5e-3_f64; let f = |y: f64| 0.5 * (y * (rr * rr - y * y).sqrt() + rr * rr * (y / rr).asin());
                        let exact = 2e-4 * (f(y1) - f(y0) - 5.2e-3 * (y1 - y0));
                        for (who, b) in [("back", &back), ("native", &body)] {
                            let t = std::time::Instant::now();
                            let i = topo::intersect(b, &brick, tol()).map(|r| r.body().map(|b| vol(&b.body).0)).map_err(|e| format!("{e:?}").chars().take(200).collect::<String>());
                            let ti = t.elapsed().as_secs_f64();
                            let d = topo::subtract(b, &brick, tol()).map(|r| r.body().map(|b| (vol(&b.body).0, cells(&b.body)))).map_err(|e| format!("{e:?}").chars().take(200).collect::<String>());
                            println!("NOTCH {case} {who}: I {i:?} exact {exact:.9e}; D {d:?} exact {:.9e}; {ti:.1} s and {:.1} s", want - exact, t.elapsed().as_secs_f64() - ti);
                        }
                        continue;
                    }
                    let block = topo::test_support::brick::<f64>((c[0] + s[0], c[0] + s[0] + 0.05), (c[1] - 0.05, c[1] + 0.05), (c[2] - 0.05 + s[2], c[2] + 0.05 + s[2]), tol());
                    let block = topo::finish(topo::Built::of(block), tol()).unwrap();
                    let one = |r: Result<topo::BooleanResult<f64>, topo::BooleanError>| match r { Ok(r) => match r.body() { Some(b) => Ok(vol(&b.body).0), None => Ok(0.0) }, Err(e) => Err(format!("{e:?}").chars().take(160).collect::<String>()) };
                    let (i, d) = (one(topo::intersect(&back, &block, tol())), one(topo::subtract(&back, &block, tol())));
                    let (ni, _) = (one(topo::intersect(&body, &block, tol())), ());
                    let sum = match (&i, &d) { (Ok(a), Ok(b)) => format!("sum/whole-1 {:.2e}", (a + b) / v - 1.0), _ => String::new() };
                    format!(" boolean I {i:?} D {d:?} {sum}; on the native body I {ni:?}; {:.0} s", t2.elapsed().as_secs_f64())
                } else { String::new() };
                println!("SCREW {case}: built {built:.1} s, imported {took:.1} s, cells {:?} -> {:?} {}, volume {v:.9e} pad {pad:.1e} want {want:.9e} rel {:.2e}, mesh {m} rel {:.2e}{boolean}", cells(&body), cells(&back), cells(&body) == cells(&back), v / want - 1.0, mv / want - 1.0);
            }
            Ok(_) => println!("SCREW {case}: imported as no solid, {took:.1} s"),
            Err(e) => println!("SCREW {case}: REFUSED after {took:.1} s: {}", e.render().chars().take(400).collect::<String>()),
        }
    }
}
