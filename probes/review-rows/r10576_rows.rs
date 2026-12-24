#![allow(dead_code, clippy::all, clippy::pedantic, missing_docs)]
#[path = "a_face_across_its_walls_seam_is_embedded.rs"]
mod own;
use geom::{NurbsSurface, SurfaceKind};
use geom_brep::ChartAxis::{self, U, V};
use geom_core::{Band, Tol};
use topo::clearance::*;
use topo::test_support::*;
use topo::{Body, FaceKey};
fn cap() -> usize { std::env::var("RCAP").ok().and_then(|x| x.parse().ok()).unwrap_or(65_536) }
fn tol() -> Tol { Tol::witness() }
fn band() -> Band { Band::linear(tol()).unwrap() }
fn ask_at(what: &str, b: &Body<f64>, faces: Vec<FaceKey>, band: Band) {
    let t = std::time::Instant::now();
    let rects = match (Side { body: b, faces: faces.clone() }).windows(Which::First, band) {
        Ok(w) => format!("{:?} loops {:?}", w.rects().iter().map(|r| (r.1, r.2)).collect::<Vec<_>>(), w.loops().iter().map(|l| l.1).collect::<Vec<_>>()),
        Err(e) => format!("{e:?}"),
    };
    let of = match topo::geometric(b, tol()) { Ok(o) => o, Err(e) => { println!("R {what}: TIER3 REFUSES {:.300}", format!("{e:?}")); println!("R   window {rects}"); let r = embedded(&topo::Geometric::fixture(b), faces, band, Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: cap() }).verdict; println!("R   on fixture facts: {:.420}", format!("{r:?}")); return; } };
    let r = embedded(&of, faces, band, Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: cap() }).verdict;
    println!("R {what}: {:.420}\nR   window {rects} [{:.0?}]", format!("{r:?}"), t.elapsed());
}
fn ask(what: &str, b: &Body<f64>, faces: Vec<FaceKey>) { ask_at(what, b, faces, band()) }
fn walls(b: &Body<f64>) -> Vec<FaceKey> {
    b.faces().map(|(k, _)| k).filter(|&k| b.face_surface(k).unwrap().kind() == SurfaceKind::Nurbs).collect()
}
fn each(what: &str, b: &Body<f64>) { for (i, w) in walls(b).into_iter().enumerate() { ask(&format!("{what} wall{i}"), b, vec![w]); } }
const CORNERED: [(usize, (f64, f64)); 2] = [(1, (0.4, 0.35)), (16, (0.4, -0.35))];
const CURLED: [(usize, (f64, f64)); 2] = [(1, (2.0, -2.0)), (16, (2.0, 2.0))];
/// The curl turned to stand at knot 5/16, columns 5 and 6.
fn curl5() -> NurbsSurface<f64> {
    let th = 5.0 * std::f64::consts::TAU / 16.0; let (s, c) = th.sin_cos();
    let r = |(x, y): (f64, f64)| (c * x - s * y, s * x + c * y);
    barrel_moved(1.0, &[(6, r((2.0, -2.0))), (5, r((2.0, 2.0)))])
}

/// Anchor moved round a face that ends on the seam.
#[test] fn anchor() {
    for (what, wall) in [("smooth", barrel(1.0, 0.0)), ("cornered", barrel_moved(1.0, &CORNERED)), ("weighted1.1", barrel_weighted(1.1, 0.8))] {
        let p = if what == "weighted1.1" { 1.1 } else { 1.0 };
        for which in 0..2 { for n in 0..4 {
            let mut b = barrel_solid_closed_in(&wall, U, (0.0, 0.5 * p), tol());
            let f = walls(&b)[which];
            r_turn_first(&mut b, f, n);
            ask(&format!("anchor {what} wall{which} first+{n}"), &b, vec![f]);
        } }
    }
}
#[test] fn whole() {
    for axis in [U, V] { for a in [0.3, 0.0] { for n in 0..3 {
        let mut b = r_whole(&barrel(1.0, 0.0), axis, a, false, tol());
        let f = walls(&b)[0]; r_turn_first(&mut b, f, n);
        ask(&format!("whole {axis:?} cut {a} first+{n}"), &b, vec![f]);
        if n == 0 { let all = b.faces().map(|(k, _)| k).collect(); ask(&format!("whole {axis:?} cut {a} BODY"), &b, all); }
    } } }
}
#[test] fn winding() {
    for axis in [U, V] { for a in [0.3, 0.0] {
        let r = std::panic::catch_unwind(|| r_whole(&barrel(1.0, 0.0), axis, a, true, tol()));
        match r { Ok(b) => each(&format!("winding {axis:?} {a}"), &b), Err(_) => println!("R winding {axis:?} {a}: builder panics") }
    } }
}
#[test] fn dome() {
    for axis in [U, V] { for cuts in [(0.3, 0.7), (0.3, 0.95), (0.0, 0.5)] {
        let r = std::panic::catch_unwind(|| r_dome_solid(&r_dome(1.0), axis, cuts, tol()));
        match r { Ok(b) => each(&format!("dome {axis:?} {cuts:?}"), &b), Err(_) => println!("R dome {axis:?} {cuts:?}: builder panics") }
    } }
}
#[test] fn patch() {
    for h in [1.01, 1.003, 1.0015] {
        match r_patch_top(h, tol()) { (Ok(b), top) => {
            ask(&format!("patch {h} top"), &b, vec![top]);
            let bot = b.faces().map(|(k, _)| k).find(|&k| b.face_surface(k).unwrap().kind() == SurfaceKind::Plane).unwrap();
            ask(&format!("patch {h} top+floor"), &b, vec![top, bot]);
        }, (Err(e), _) => println!("R patch {h}: {e:.400}") }
    }
}
#[test] fn crossing_a() {
    each("X curl5 whole cut .3125 (want Crosses)", &r_whole(&curl5(), U, 0.3125, false, tol()));
}
#[test] fn crossing_a2() {
    each("X curl5 nearly whole", &barrel_solid_split_on_the_seam(&curl5(), U, (0.3120, 0.3130), tol()));
}
#[test] fn crossing_b() {
    let w = barrel_moved(1.0, &CURLED);
    for cuts in [(0.0, 0.96), (0.0, 0.9), (0.075, 0.9), (0.05, 0.9)] {
        let b = barrel_solid_split_on_the_seam_or(&w, cuts);
        each(&format!("X curled cuts {cuts:?}"), &b);
        ask(&format!("X curled cuts {cuts:?} PAIR (never Embedded)"), &b, walls(&b));
    }
}
#[test] fn crossing_c() {
    let w = barrel_moved(1.0, &CURLED);
    for cuts in [(0.0, 0.5), (0.3, 0.7)] {
        let b = barrel_solid_closed_in(&w, V, cuts, tol());
        each(&format!("X curled cuts {cuts:?}"), &b);
        let all = b.faces().map(|(k, _)| k).collect(); ask(&format!("X curled cuts {cuts:?} BODY"), &b, all);
    }
}
fn barrel_solid_split_on_the_seam_or(w: &NurbsSurface<f64>, cuts: (f64, f64)) -> Body<f64> {
    if cuts.0 > 0.0 { barrel_solid_split_on_the_seam(w, U, cuts, tol()) } else { barrel_solid_closed_in(w, U, cuts, tol()) }
}
/// The question asked finer than the body's gap.
#[test] fn bands() {
    let e = tol().eps();
    let w = barrel(1.0, 0.25 * e);
    for (z, x) in [(0.1, 1.0), (0.01, 0.1)] {
        let q = Band::new(z * e, x * e).unwrap();
        for cuts in [(0.3, 0.95), (0.0, 0.5)] {
            let b = barrel_solid_closed_in(&w, U, cuts, tol());
            for f in walls(&b) { ask_at(&format!("band {z}e {cuts:?}"), &b, vec![f], q); }
        }
        let b = barrel_solid_split_on_the_seam(&w, U, (0.3, 0.95), tol());
        for f in walls(&b) { ask_at(&format!("band {z}e split"), &b, vec![f], q); }
        let b = r_whole(&w, U, 0.0, false, tol());
        for f in walls(&b) { ask_at(&format!("band {z}e whole"), &b, vec![f], q); }
    }
}

fn env(k: &str, d: f64) -> f64 { std::env::var(k).ok().and_then(|x| x.parse().ok()).unwrap_or(d) }
#[test] fn one_whole() {
    let mut b = r_whole(&barrel(1.0, 0.0), U, env("RA", 0.3), false, tol());
    let f = walls(&b)[0]; r_turn_first(&mut b, f, env("RN", 0.0) as usize);
    ask(&format!("one_whole cut {} first {}", env("RA", 0.3), env("RN", 0.0)), &b, vec![f]);
}
#[test] fn one_curl() {
    let w = barrel_moved(1.0, &CURLED);
    let b = barrel_solid_split_on_the_seam_or(&w, (env("RA", 0.0), env("RB", 0.9)));
    each(&format!("curl {} {}", env("RA", 0.0), env("RB", 0.9)), &b);
    if env("RP", 0.0) > 0.0 { ask("curl PAIR", &b, walls(&b)); }
}
/// A curl far from the seam, crossing itself near both ends of the lap about its face.
#[test] fn one_curl5() {
    let b = barrel_solid_split_on_the_seam(&curl5(), U, (env("RA", 0.22), env("RB", 0.24)), tol());
    ask("curl5", &b, vec![*walls(&b).last().unwrap()]);
}
#[test] fn one_curl5b() {
    let b = barrel_solid_closed_in(&curl5(), U, (env("RA", 0.0), env("RB", 0.7)), tol());
    for (i, f) in walls(&b).into_iter().enumerate() { if i as f64 == env("RW", i as f64) { ask(&format!("curl5b {} {} wall{i}", env("RA", 0.0), env("RB", 0.7)), &b, vec![f]); } }
}
/// A flat open patch, its face bounded by a chord and a parabola that bulges to u = 0.05 with its control at -0.1.
#[test] fn open_bulge() {
    use std::sync::Arc;
    use geom::{Curve3, NurbsCurve2, NurbsCurve3, Surface};
    use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve};
    use geom_core::{Point2, Point3, spline::KnotVector};
    use topo::construction::*;
    for mid in [0.1, -0.1] {
        let lin = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let q = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let p3 = |u: f64, v: f64| Point3::new(u, v, 0.0);
        let net = NurbsSurface::new(lin(), lin(), vec![p3(0., 0.), p3(0., 1.), p3(1., 0.), p3(1., 1.)], vec![1.0; 4]).unwrap();
        let mut b = Body::<f64>::new();
        let seed = b.mvfs(p3(0.4, 0.2), FaceSense::ALONG).unwrap();
        let key = b.set_face_surface(seed.face, FaceSurface::New { surface: Surface::Nurbs(Arc::new(net)), sense: FaceSense::ALONG }).unwrap();
        let line = b.mev_line(MevSite::Lone { r#loop: seed.r#loop }, p3(0.4, 0.8), tol()).unwrap();
        let c = [(0.4, 0.8), (mid, 0.5), (0.4, 0.2)];
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart_image(key, Pcurve::General(Arc::new(NurbsCurve2::new(q(), c.map(|(u, v)| Point2::new(u, v)).to_vec(), vec![1.0; 3]).unwrap()))),
            carrier: Curve3::Nurbs(Arc::new(NurbsCurve3::new(q(), c.map(|(u, v)| p3(u, v)).to_vec(), vec![1.0; 3]).unwrap())),
            param_start: 0.0, param_end: 1.0,
        };
        let cut = match b.mef(MefSite::Chords { he1: line.he_minus, he2: line.he_plus }, spec, FaceSurface::Inherit, tol()) { Ok(c) => c, Err(e) => { println!("R bulge {mid}: mef {e:?}"); continue; } };
        if let Err(e) = topo::mint_pcurves_of(&mut b, &[seed.face, cut.face], tol()) { println!("R bulge {mid}: mint {e:?}"); continue; }
        for f in [seed.face, cut.face] { ask(&format!("bulge control {mid}"), &b, vec![f]); }
    }
}
#[test] fn wit() {
    let b = r_whole(&barrel(1.0, 0.0), U, 0.3, false, tol());
    let f = walls(&b)[0];
    println!("R tier3 ok {}", topo::geometric(&b, tol()).is_ok());
    for u in [0.5, -0.5, 1.1, 0.1] { println!("R witness u {u}: {}", r_witness(&b, f, (u, 0.4), band())); }
}
