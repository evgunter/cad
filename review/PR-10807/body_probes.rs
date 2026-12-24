//! Probe: thin and ordinary bodies, one line each, for comparing trees.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Affine3, Mat3, Point2, Point3, Tol, UnitVec3, Vec3};
use profile::{Profile, RawLoop as _, SketchPlane, test_support::bulge_loop};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support::{brick, cylinder_of_arcs_at, try_revolved_about_y_at};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, Body, BooleanResult};

type F = AtRestBody<f64>;
fn tol() -> Tol { Tol::witness() }
fn clip(s: String) -> String { let s = s.replace('\n', " "); s.chars().take(420).collect() }
fn fin(b: Body<f64>) -> Result<F, String> {
    topo::finish(topo::Built::of(b), tol()).map_err(|e| clip(format!("FINISH {e:?}")))
}
fn tally(b: &Body<f64>) -> String {
    format!("OK f{} e{} v{}", b.faces().count(), b.edges().count(), b.vertices().count())
}
fn out(r: Result<BooleanResult<f64>, topo::BooleanError>) -> String {
    match r {
        Ok(BooleanResult::Body(b)) => {
            format!("{} {:?}", tally(&b.body), b.kind)
        }
        Ok(_) => "EMPTY".into(),
        Err(e) => clip(format!("ERR {e:?}")),
    }
}
fn say(name: &str, f: impl FnOnce() -> String) {
    let t = std::time::Instant::now();
    let s = catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|p| {
        let m = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_string()));
        clip(format!("PANIC {m:?}"))
    });
    println!("@@ {name} :: {s}");
    eprintln!("## {:.2}s {name}", t.elapsed().as_secs_f64());
}
fn ops(name: &str, a: impl Fn() -> Body<f64>, b: impl Fn() -> Body<f64>) {
    let get = |f: &dyn Fn() -> Body<f64>| -> Result<F, String> {
        catch_unwind(AssertUnwindSafe(f)).map_err(|_| "BUILD PANIC".to_string()).and_then(fin)
    };
    let (x, y) = (get(&a), get(&b));
    let (x, y) = match (x, y) {
        (Ok(x), Ok(y)) => (x, y),
        (x, y) => { println!("@@ {name} operands :: {:?} | {:?}", x.err(), y.err()); return; }
    };
    say(&format!("{name} u"), || out(topo::union(&x, &y, tol())));
    say(&format!("{name} n"), || out(topo::intersect(&x, &y, tol())));
    say(&format!("{name} a-b"), || out(topo::subtract(&x, &y, tol())));
    say(&format!("{name} b-a"), || out(topo::subtract(&y, &x, tol())));
}
/// The prism of `pts` (x, z) along y over `y`.
fn prism(pts: &[(f64, f64)], y: (f64, f64)) -> Body<f64> {
    let p = bulge_loop(pts.iter().map(|&(a, b)| (Point2::new(a, b), 0.0)).collect());
    let v = Profile::new(SketchPlane::xy(), vec![p]).validate(tol()).unwrap();
    let b = extrude(&v, Extrusion::Distance { depth: y.1 - y.0, side: ExtrudeSide::Along }, tol()).unwrap().body.into_body();
    // (x, z, depth) -> (x, y1 - depth, z)
    let m = Mat3::from_cols(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, -1.0, 0.0));
    moved(&b, m, Vec3::new(0.0, y.1, 0.0))
}
fn moved(b: &Body<f64>, m: Mat3<f64>, t: Vec3<f64>) -> Body<f64> {
    topo::transform_rigid(b, &geom_core::test_support::rigid(&Affine3::from_parts(m, t), tol())).unwrap()
}
fn tilt_y(b: &Body<f64>, a: f64, about: Vec3<f64>) -> Body<f64> {
    let (s, c) = a.sin_cos();
    let m = Mat3::from_cols(Vec3::new(c, 0.0, s), Vec3::new(0.0, 1.0, 0.0), Vec3::new(-s, 0.0, c));
    moved(b, m, about - m * about)
}
fn bk(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<f64> { brick::<f64>(x, y, z, tol()) }
fn revolved(pts: &[(f64, f64)]) -> Body<f64> {
    try_revolved_about_y_at(pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect(), sweep::Revolution::Full, tol()).unwrap()
}
fn cut(name: &str, a: impl Fn() -> Body<f64>, o: Point3<f64>, n: Vec3<f64>) {
    say(name, || {
        let x = match fin(a()) { Ok(x) => x, Err(e) => return e };
        let plane = topo::SplitPlane { origin: o, normal: UnitVec3::checked(n.normalize()) };
        match topo::split(&x, &plane, tol()) {
            Ok(r) => clip(format!("OK {} chars", format!("{r:?}").matches("Face {").count())),
            Err(e) => clip(format!("ERR {e:?}")),
        }
    });
}
fn blends(name: &str, a: impl Fn() -> Body<f64>, r: f64, pick: impl Fn(Point3<f64>, Point3<f64>) -> bool) {
    say(name, || {
        let x = match fin(a()) { Ok(x) => x, Err(e) => return e };
        let edges: Vec<_> = x.edges().filter_map(|(k, e)| {
            let c = x.get_curve_geom(e.curve)?.certified()?;
            let (t0, t1) = c.params();
            pick(c.carrier().eval(t0), c.carrier().eval(t1)).then_some(k)
        }).collect();
        match sweep::fillet::fillet_edges(&x, &edges, r, tol()) {
            Ok(f) => tally(&f.body),
            Err(e) => clip(format!("ERR n{} {e:?}", edges.len())),
        }
    });
}
fn suite(tag: &str, t: f64) {
    let u = (0.0, 1.0);
    let block = || bk(u, u, u);
    let n = |s: &str| format!("{tag} {s}");
    ops(&n("plate-on"), block, || bk(u, u, (1.0, 1.0 + t)));
    ops(&n("plate-part"), block, || bk((0.25, 1.5), (0.25, 0.75), (1.0, 1.0 + t)));
    ops(&n("overlap"), block, || bk((0.25, 1.5), (-0.5, 0.75), (1.0 - t, 2.0)));
    ops(&n("step"), block, || bk((1.0, 2.0), u, (0.0, 1.0 + t)));
    ops(&n("step-over"), block, || bk((0.5, 2.0), u, (0.0, 1.0 + t)));
    ops(&n("gap"), block, || bk((1.0 + t, 2.0), u, u));
    let wedge = || prism(&[(0.0, 1.0), (1.0, 1.0), (1.0, 1.0 + t)], u);
    ops(&n("wedge-on"), block, wedge);
    ops(&n("wedge-half"), block, || prism(&[(0.0, 1.0), (0.5, 1.0), (0.5, 1.0 + t)], (0.25, 0.75)));
    ops(&n("wedge-long"), || bk((0.0, 100.0), u, u), || prism(&[(0.0, 1.0), (100.0, 1.0), (100.0, 1.0 + t)], u));
    ops(&n("taper-beside"), || prism(&[(0.0, 0.0), (1.0, 0.0), (1.0 - t, 1.0), (0.0, 1.0)], u), || bk((1.0, 2.0), u, u));
    ops(&n("taper-on"), || prism(&[(0.0, 0.0), (1.0, 0.0), (1.0 - t, 1.0), (t, 1.0)], u), || bk(u, u, (1.0, 2.0)));
    ops(&n("taper-in"), block, || prism(&[(0.0, 0.0), (1.0, 0.0), (1.0 - t, 1.0), (t, 1.0)], u));
    ops(&n("tilted-slab"), block, || tilt_y(&bk((-1.0, 2.0), (-1.0, 2.0), (1.0, 2.0)), t, Vec3::new(0.0, 0.0, 1.0)));
    ops(&n("tilted-far"), block, || tilt_y(&bk((-50.0, 50.0), (-1.0, 2.0), (1.0, 2.0)), t, Vec3::new(0.0, 0.0, 1.0)));
    ops(&n("tilted-in"), block, || tilt_y(&bk((0.25, 0.75), (0.25, 0.75), (0.5, 1.0)), t, Vec3::new(0.25, 0.0, 1.0)));
    let c = Point2::new(0.5, 0.5);
    let cyl = |r: f64, z0: f64, h: f64| cylinder_of_arcs_at(3, r, c, z0, h, tol());
    ops(&n("boss-thin"), block, || cyl(0.25, 1.0, t));
    ops(&n("boss-sunk"), block, || cyl(0.25, 1.0 - t, 0.5));
    ops(&n("hole-floor"), block, || cyl(0.25, t, 2.0));
    ops(&n("hole-wall"), block, || cyl(0.5 - t, -0.5, 2.0));
    ops(&n("rod-sleeve"), || cyl(0.5, 0.0, 1.0), || cyl(0.5 - t, -0.5, 2.0));
    ops(&n("rod-step"), || cyl(0.5, 0.0, 1.0), || cyl(0.5 - t, 1.0, 1.0));
    let full = |r0: f64, r1: f64, y: (f64, f64)| revolved(&[(0.0, y.0), (r0, y.0), (r1, y.1), (0.0, y.1)]);
    ops(&n("cone-on-rod"), || full(0.5, 0.5, u), || full(0.5, 0.5 - t, (1.0, 2.0)));
    ops(&n("cone-in-rod"), || full(0.5, 0.5, u), || full(0.5, 0.5 - t, u));
    ops(&n("disc-thin"), || full(0.5, 0.5, u), || full(0.5, 0.5, (1.0, 1.0 + t)));
    ops(&n("cone-steps"), || full(0.5, 0.25, u), || full(0.25, t.max(1e-12), (1.0, 2.0)));
    let up = Vec3::new(0.0, 0.0, 1.0);
    cut(&n("cut-off-top"), block, Point3::new(0.0, 0.0, 1.0 - t), up);
    cut(&n("cut-tilt"), block, Point3::new(0.0, 0.0, 1.0), Vec3::new(t, 0.0, 1.0));
    cut(&n("cut-tilt-mid"), block, Point3::new(0.5, 0.0, 1.0), Vec3::new(t, 0.0, 1.0));
    cut(&n("cut-tilt-in"), block, Point3::new(0.0, 0.0, 0.5), Vec3::new(t, 0.0, 1.0));
    cut(&n("cut-wedge"), wedge, Point3::new(0.5, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    cut(&n("cut-rod-ruling"), || cyl(0.5, 0.0, 1.0), Point3::new(1.0 - t, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    cut(&n("cut-rod-top"), || cyl(0.5, 0.0, 1.0), Point3::new(0.5, 0.5, 1.0), Vec3::new(t, 0.0, 1.0));
    let top = |p: Point3<f64>, q: Point3<f64>| p.z > 0.9 && q.z > 0.9 && (p.x - q.x).abs() < 1e-9;
    blends(&n("fillet-small"), block, t, top);
    blends(&n("fillet-leaves"), block, 0.5 - t, top);
    let half = |p: Point3<f64>, q: Point3<f64>| p.z > 0.9 && q.z > 0.9 && p.x > 0.9 && q.x > 0.9;
    blends(&n("fillet-side"), block, 1.0 - t, half);
}
/// Long bodies whose faces meet at a decided angle and stand a few `t` apart.
fn long(tag: &str, t: f64, len: f64) {
    let n = |s: &str| format!("{tag} L{len} {s}");
    let y = (0.0, len);
    let pole = || bk((0.25, 0.75), (0.25 * len, 0.75 * len), (0.5, 2.0));
    let shapes: Vec<(&str, Vec<(f64, f64)>)> = vec![
        ("chamfer", vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0 - t), (1.0 - t, 1.0), (0.0, 1.0)]),
        ("chamfer-flat", vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0 - t), (0.9, 1.0), (0.0, 1.0)]),
        ("ridge", vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 1.0 + t), (0.0, 1.0)]),
        ("ridge-off", vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.1, 1.0 + t), (0.0, 1.0)]),
        ("valley", vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 1.0 - t), (0.0, 1.0)]),
        ("lip", vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0 + t), (0.5, 1.0 + t), (0.5, 1.0), (0.0, 1.0)]),
        ("rod3", vec![(0.0, 0.0), (t * 1.155, 0.0), (t * 0.5775, t)]),
    ];
    for (name, pts) in shapes {
        say(&n(name), || fin(prism(&pts, y)).map_or_else(|e| e, |b| tally(&b)));
        ops(&n(name), || prism(&pts, y), pole);
    }
}
/// A wheel of radius `r` faceted at chord `c`, `h` deep.
fn facet(tag: &str, r: f64, sides: usize, h: f64) {
    let pts: Vec<(f64, f64)> = (0..sides).map(|i| {
        let a = core::f64::consts::TAU * i as f64 / sides as f64;
        (r * a.cos(), r * a.sin())
    }).collect();
    let c = core::f64::consts::TAU / sides as f64;
    say(&format!("{tag} r{r} n{sides} h{h} standoff {:.2e}", r * c * c), || fin(prism(&pts, (0.0, h))).map_or_else(|e| e, |b| tally(&b)));
}
/// A bar `2w` wide and `l` long, half its top planed down by `a` degrees.
#[test] fn xplaned() {
    for (w, a) in [(1e-4, 1.0f64), (1e-4, 3.0), (1e-4, 5.0), (2e-4, 1.0), (2e-4, 2.0), (3e-4, 1.0), (5e-4, 0.5), (1e-3, 0.3), (5e-4, 2.0)] {
        for l in [1e-3, 1e-2, 1e-1] {
            let bar = || prism(&[(-w, -4.0 * w), (w, -4.0 * w), (w, 0.0), (-w, 0.0)], (0.0, l));
            let m = 10.0 * w;
            let cutter = || tilt_y(&prism(&[(0.0, 0.0), (m, 0.0), (m, m), (0.0, m)], (-m, l + m)), -a.to_radians(), Vec3::new(0.0, 0.0, 0.0));
            say(&format!("planed w{w} a{a} l{l} off/eps {:.1}", w * a.to_radians().sin() / tol().eps()), || {
                match (fin(bar()), fin(cutter())) { (Ok(x), Ok(y)) => out(topo::subtract(&x, &y, tol())), (x, y) => format!("OPERANDS {:?} {:?}", x.err(), y.err()) }
            });
        }
    }
}
/// The loft of two regular `n`-gons, `r` and `s` in radius, `h` apart: a faceted countersink.
#[test] fn wfrustum() {
    for (r, s, h, n) in [(4e-3, 2.6e-3, 1e-3, 100usize), (4e-3, 3e-3, 1e-3, 100), (3e-3, 2.6e-3, 5e-4, 100), (6e-3, 3e-3, 2e-3, 100), (4e-3, 3e-3, 3e-3, 100), (2.5e-3, 1.5e-3, 6e-4, 72), (4e-3, 3e-3, 1e-3, 48), (4e-3, 2.6e-3, 4e-3, 100), (20e-3, 16e-3, 2e-3, 240), (4e-3, 2.6e-3, 1e-3, 96), (4e-3, 2.6e-3, 1e-3, 64)] {
        let turn = core::f64::consts::TAU / n as f64;
        let gon = |r: f64| vec![profile::ProfileLoop::polygon((0..n).map(|i| Point2::new(r * (turn * i as f64).cos(), r * (turn * i as f64).sin())))];
        let off = r * turn * turn.sin() * h / h.hypot(r - s) / tol().eps();
        say(&format!("frustum r{r} s{s} h{h} n{n} off/eps {off:.1}"), || match sweep::loft_body::<f64>(&[gon(r), gon(s)], &sweep::test_support::stacked_at(&[0.0, h]), 1, tol()) {
            Ok(b) => { let b = b.body.into_body(); let k = b.faces().filter(|&(f, _)| b.face(f).unwrap().surface().unwrap().kind() == geom::SurfaceKind::Plane).count(); format!("planes {k} {}", tally(&b)) }
            Err(e) => clip(format!("ERR {e:?}")),
        });
    }
}
/// Polygons of many sides, chamfered round the top; and a bar whose top is planed to an arc, one cut after another.
#[test] fn vnative() {
    for (r, n, d) in [(3e-3, 100usize, 1e-3), (3e-3, 100, 2e-4), (3.4e-3, 100, 5e-4), (3e-3, 64, 5e-4), (1.4e-3, 64, 3e-4), (12e-3, 200, 1e-3), (17.5e-3, 240, 1e-3), (6e-3, 128, 1e-3), (5e-3, 100, 1e-3)] {
        let turn = core::f64::consts::TAU / n as f64;
        let pts: Vec<(f64, f64)> = (0..n).map(|i| (r * (turn * i as f64).cos(), r * (turn * i as f64).sin())).collect();
        say(&format!("chamfer r{r} n{n} d{d} wall {:.1} chamfer {:.1}", r * turn * turn.sin() / tol().eps(), r * turn * turn.sin() * 0.5f64.sqrt() / tol().eps()), || {
            let x = match fin(prism(&pts, (0.0, 5e-3))) { Ok(x) => x, Err(e) => return e };
            let top = |q: Point3<f64>| q.y > 4.9e-3;
            let edges: Vec<_> = x.edges().filter_map(|(k, e)| { let c = x.get_curve_geom(e.curve)?.certified()?; let (a, b) = c.params(); (top(c.carrier().eval(a)) && top(c.carrier().eval(b))).then_some(k) }).collect();
            match sweep::blend::chamfer_edges(&x, &edges, d, tol()) { Ok(f) => tally(&f.body), Err(e) => clip(format!("ERR n{} {e:?}", edges.len())) }
        });
    }
}
#[test] fn uplaned() {
    for (r, turn, k, l) in [(2e-3f64, 0.0628f64, 4usize, 5e-3f64), (3e-3, 0.0628, 4, 5e-3), (2e-3, 0.0628, 10, 2e-2), (10e-3, 0.0262, 6, 2e-2), (100e-3, 0.008, 6, 5e-2), (1e-3, 0.0628, 4, 5e-3)] {
        say(&format!("planed arc r{r} turn{turn} cuts{k} l{l} strip {:.1}", r * turn * turn.sin() * 2.0 / 2.0 / tol().eps()), || {
            let w = 4.0 * r;
            let mut x = match fin(prism(&[(-w, -w), (w, -w), (w, w), (-w, w)], (0.0, l))) { Ok(x) => x, Err(e) => return e };
            for i in 0..k {
                let a = turn * (i as f64 - k as f64 / 2.0);
                let cutter = tilt_y(&prism(&[(-3.0 * w, r), (3.0 * w, r), (3.0 * w, 5.0 * w), (-3.0 * w, 5.0 * w)], (-l, 2.0 * l)), a, Vec3::new(0.0, 0.0, 0.0));
                let c = match fin(cutter) { Ok(c) => c, Err(e) => return e };
                x = match topo::subtract(&x, &c, tol()) { Ok(BooleanResult::Body(b)) => b.body, Ok(_) => return format!("cut {i}: empty"), Err(e) => return clip(format!("ERR cut {i} {e:?}")) };
            }
            tally(&x)
        });
    }
}
/// A bar 40 half widths wide, its top a shallow roof of `a` degrees each way, trimmed to `2w` about the ridge.
#[test] fn sroof() {
    for (w, a) in [(1e-4, 4.0f64), (7.5e-4, 0.5), (2e-3, 0.2), (5e-3, 0.08), (2e-3, 0.4), (7.5e-4, 0.1)] {
        let (big, l, t) = (40.0 * w, 2e-2, a.to_radians().tan());
        let roof = || prism(&[(-big, -5e-3), (big, -5e-3), (big, -big * t), (0.0, 0.0), (-big, -big * t)], (0.0, l));
        let far = w * (2.0 * a.to_radians()).sin() / tol().eps();
        ops(&format!("roof w{w} a{a} far {far:.1} bar"), roof, || prism(&[(-w, -1e-2), (w, -1e-2), (w, 1e-2), (-w, 1e-2)], (-l, 2.0 * l)));
        cut(&format!("roof w{w} a{a} far {far:.1} split one side"), roof, Point3::new(w, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        ops(&format!("roof w{w} a{a} far {far:.1} pocket beside"), roof, || prism(&[(w, -1e-3), (big * 2.0, -1e-3), (big * 2.0, 1e-2), (w, 1e-2)], (-l, 2.0 * l)));
        // Both sides pocketed: a rib left standing.
        say(&format!("roof w{w} a{a} far {far:.1} rib"), || {
            let pocket = |s: f64| if s > 0.0 { prism(&[(w, -1e-3), (big * 2.0, -1e-3), (big * 2.0, 1e-2), (w, 1e-2)], (-l, 2.0 * l)) } else { prism(&[(-big * 2.0, -1e-3), (-w, -1e-3), (-w, 1e-2), (-big * 2.0, 1e-2)], (-l, 2.0 * l)) };
            let mut x = match fin(roof()) { Ok(x) => x, Err(e) => return e };
            for s in [1.0, -1.0] { let c = fin(pocket(s)).unwrap(); x = match topo::subtract(&x, &c, tol()) { Ok(BooleanResult::Body(b)) => b.body, Ok(_) => return "EMPTY".into(), Err(e) => return clip(format!("ERR {s} {e:?}")) }; }
            tally(&x)
        });
    }
}
/// The roof trimmed by walls square to each facet: pockets, a bar, and the bar with its ends inside the roof's.
#[test] fn rsquare() {
    for (w, a) in [(1e-4, 2.0f64), (1e-4, 2.6), (2e-4, 1.0), (7.5e-4, 0.3), (2e-3, 0.1), (5e-3, 0.04), (5e-3, 0.055), (2e-3, 0.4)] {
        let (big, l, r) = (40.0 * w, 2e-2, a.to_radians());
        let t = r.tan();
        let roof = || prism(&[(-big, -5e-3), (big, -5e-3), (big, -big * t), (0.0, 0.0), (-big, -big * t)], (0.0, l));
        let far = w * (2.0 * r).sin() / tol().eps();
        // The wall through the facet's point at w, square to the facet: along (sin a, cos a) up.
        let at = |z: f64| (w + z * r.sin(), -w * t + z * r.cos());
        let (hi, lo) = (at(5e-3), at(-1e-3));
        for (tag, y) in [("through", (-l, 2.0 * l)), ("inside", (0.25 * l, 0.75 * l))] {
            let bar = || prism(&[(-lo.0, lo.1), lo, hi, (-hi.0, hi.1)], y);
            say(&format!("square w{w} a{a} far {far:.1} bar {tag} n"), || match (fin(roof()), fin(bar())) { (Ok(x), Ok(y)) => out(topo::intersect(&x, &y, tol())), (x, y) => format!("OPERANDS {:?} {:?}", x.err(), y.err()) });
        }
        say(&format!("square w{w} a{a} far {far:.1} rib"), || {
            let pocket = |s: f64| { let q = [lo, (big * 2.0, lo.1), (big * 2.0, hi.1), hi]; if s > 0.0 { prism(&q, (-l, 2.0 * l)) } else { let m: Vec<_> = q.iter().rev().map(|&(x, z)| (-x, z)).collect(); prism(&m, (-l, 2.0 * l)) } };
            let mut x = match fin(roof()) { Ok(x) => x, Err(e) => return e };
            for s in [1.0, -1.0] { let c = fin(pocket(s)).unwrap(); x = match topo::subtract(&x, &c, tol()) { Ok(BooleanResult::Body(b)) => b.body, Ok(_) => return "EMPTY".into(), Err(e) => return clip(format!("ERR {s} {e:?}")) }; }
            tally(&x)
        });
    }
}
macro_rules! longs { ($($n:ident $k:expr;)*) => {$(#[test] fn $n() { let t = $k * tol().eps(); long(stringify!($n), t, 1.0); long(stringify!($n), t, 20.0); })*} }
longs! { l03 3.0; l06 6.0; l08 8.0; l09p5 9.5; l12 12.0; l25 25.0; }
#[test] fn facets() {
    let e = tol().eps();
    for s in [3.0, 8.0, 15.0] {
        // stand-off r·(2π/n)²
        let r = s * e * (240.0f64 / core::f64::consts::TAU).powi(2);
        for h in [r, 0.05 * r, 1.0] { facet("facet", r, 240, h); }
    }
}
/// An arc of `sides` chords over a small part of a block's top.
#[test] fn crowns() {
    let e = tol().eps();
    for s in [3.0, 8.0, 15.0] {
        let r = 1.0; let turn = (s * e / r).sqrt(); let k = 12;
        let mut pts = vec![(0.0, 0.0), (r * turn * k as f64, 0.0)];
        for i in (0..=k).rev() { let a = turn * i as f64; pts.push((r * a.sin(), 0.01 + r * (a.cos() - (turn * k as f64).cos()))); }
        for h in [0.001, 0.02, 1.0] {
            say(&format!("crown s{s} h{h}"), || fin(prism(&pts, (0.0, h))).map_or_else(|e| e, |b| tally(&b)));
        }
    }
}
fn kept(base: &[[f64; 3]]) -> String {
    let pose = topo::test_support_meeting::Pose::turn("as drawn", [0.0, 0.0, 1.0], 0.0, [0.0; 3]);
    match topo::test_support_meeting::apex_pyramid_kept(base, &pose, tol()) { Ok(b) => tally(&b), Err(e) => clip(format!("FINISH {e:?}")) }
}
#[test] fn zneedle() {
    let e = tol().eps();
    let hair = [[-1.415_426_043_702_229_7, 0.822_326_276_293_255_4, -2_376.920_498_520_087_7],
        [-1.268_187_158_447_329_7, -0.507_411_687_462_427, 463.773_212_127_434_5],
        [-0.661_703_124_032_549, 0.496_910_230_747_216_24, 2_148.324_493_519_963]].map(|c| c.map(|x| x * e));
    say("needle hair", || kept(&hair));
    // Spikes of a regular base, r across and h tall; flat ones; leaning ones; corners cut off a block.
    for r in [6.0, 9.0, 11.0, 14.0, 20.0, 60.0, 300.0] { for h in [6.0, 12.0, 40.0, 1000.0, 1e5, 1e8] { for n in [3usize, 4, 6] { for lean in [0.0, 1.0, 30.0] {
        let base: Vec<[f64; 3]> = (0..n).map(|i| { let a = core::f64::consts::TAU * i as f64 / n as f64;
            [(r * a.cos() + lean * r) * e, r * a.sin() * e, -h * e] }).collect();
        say(&format!("spike r{r} h{h} n{n} lean{lean}"), || kept(&base));
    } } } }
    for c in [6.0, 9.0, 11.0, 14.0, 20.0, 60.0] { for l in [c, 100.0, 1e4, 1e8] {
        let base = [[c * e, 0.0, -1e-3], [0.0, l * e, -1e-3], [-c * e, -l * e, -1e-3]];
        say(&format!("blade c{c} l{l}"), || kept(&base));
    } }
}
/// Faceted cones of `n` sides, `r` across the base's radius and `h` tall, in metres.
#[test] fn yfaceted() {
    for (r, h, n) in [(2e-3, 5e-3, 100usize), (1e-2, 3e-2, 240), (5e-3, 1e-2, 64), (1.5e-3, 1e-2, 48), (1e-3, 5e-3, 24), (1e-3, 5e-3, 64), (2e-5, 1e-3, 100), (1e-5, 1e-3, 48)] {
        let turn = core::f64::consts::TAU / n as f64;
        let base: Vec<[f64; 3]> = (0..n).map(|i| [r * (turn * i as f64).cos(), r * (turn * i as f64).sin(), -h]).collect();
        say(&format!("cone r{r} h{h} n{n} off/eps {:.1}", r * turn * turn.sin() / tol().eps()), || kept(&base));
    }
}
macro_rules! at { ($($n:ident $k:expr;)*) => {$(#[test] fn $n() { suite(stringify!($n), $k * tol().eps()); })*} }
at! { t00p5 0.5; t02 2.0; t05 5.0; t09 9.0; t11 11.0; t15 15.0; t30 30.0; t100 100.0; t400 400.0; }
#[test] fn ord_1e3() { suite("ord_1e3", 1e-3); }
#[test] fn ord_1e1() { suite("ord_1e1", 0.1); }
