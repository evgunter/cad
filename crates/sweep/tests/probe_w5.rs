//! Review probes: spheroid bodies, sound and unsound, against tier 3.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, missing_docs)]
use core::f64::consts::{FRAC_PI_2, PI};
use geom::Surface;
use geom_core::*;
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::{Revolution, RevolveAxis};
use topo::{Body, LeafBody as _};

fn tol() -> Tol {
    Tol::witness()
}
fn eps() -> f64 {
    tol().eps()
}
trait Lane: Decide + Bounds + topo::AtRestPolicy {
    fn t3(b: &Body<Self>) -> Result<(), Vec<topo::ValidationError>>;
}
macro_rules! lane { ($s:ty,$d:path) => { impl Lane for $s { fn t3(b:&Body<Self>)->Result<(),Vec<topo::ValidationError>> { $d(b,tol()) } } } }
lane!(f64, topo::validate_geometric);
lane!(Interval, topo::validate_geometric);
lane!(Dual64, topo::validate_geometric_structural);
lane!(Sym<f64>, topo::validate_geometric);
lane!(Sym<Interval>, topo::validate_geometric);

/// An ellipse arc about (x, y0), or a circle's where round.
fn arc<T: Real>((x, y0): (f64, f64), (a, c): (f64, f64), sweep: f64) -> Segment<T> {
    let at = T::from_f64;
    let centre = Point2::new(at(x), at(y0));
    if a == c {
        Segment::Arc(Arc2 { centre, radius: at(a), sweep: at(sweep) })
    } else {
        Segment::Ellipse(Ellipse2 { centre, principal: UnitVec2::exact_x(), semi_u: at(a), semi_v: at(c), sweep: at(sweep) })
    }
}
fn p<T: Real>(x: f64, y: f64) -> Point2<T> {
    Point2::new(T::from_f64(x), T::from_f64(y))
}
fn on(x: f64, (a, c): (f64, f64), v: f64) -> (f64, f64) {
    (x + a * v.cos(), c * v.sin())
}
/// zone from latitude lo to hi, poles kept as poles; cone apexes `cone` beyond.
fn zone<T: Decide>(x: f64, r: (f64, f64), lo: f64, hi: f64, cone: f64) -> ProfileLoop<T> {
    let w = arc((x, 0.0), r, hi - lo);
    let mut ch = Vec::new();
    if lo == -FRAC_PI_2 {
        ch.push((p(x, -r.1), w));
    } else {
        let q = on(x, r, lo);
        ch.push((p(x, q.1 - cone), Segment::Line));
        ch.push((p(q.0, q.1), w));
    }
    let top = if hi == FRAC_PI_2 { r.1 } else {
        let q = on(x, r, hi);
        ch.push((p(q.0, q.1), Segment::Line));
        q.1 + cone
    };
    ch.push((p(x, top), Segment::Line));
    RawLoop::new(ch)
}
/// A bowl: outer lower half (a,c), inner lower half (b,d), flat lip at y=0.
fn bowl<T: Decide>(x: f64, (a, c): (f64, f64), (b, d): (f64, f64)) -> ProfileLoop<T> {
    RawLoop::new([
        (p(x, -c), arc((x, 0.0), (a, c), FRAC_PI_2)),
        (p(x + a, 0.0), Segment::Line),
        (p(x + b, 0.0), arc((x, 0.0), (b, d), -FRAC_PI_2)),
        (p(x, -d), Segment::Line),
    ])
}
/// A tube wall: ring between inner zone (b,d) and outer zone (a,c) at |y|<=h, annular.
fn ring<T: Decide>(x: f64, (a, c): (f64, f64), v: f64, bore: f64) -> ProfileLoop<T> {
    let q = on(x, (a, c), v);
    RawLoop::new([
        (p(x + bore, -q.1), Segment::Line),
        (p(q.0, -q.1), arc((x, 0.0), (a, c), 2.0 * v)),
        (p(q.0, q.1), Segment::Line),
        (p(x + bore, q.1), Segment::Line),
    ])
}
fn rev<T: Lane>(lps: Vec<ProfileLoop<T>>, x: f64, turn: Option<f64>) -> Result<Body<T>, String> {
    let r = catch_unwind(AssertUnwindSafe(|| {
        let vp = Profile::new(SketchPlane::xy(), lps).validate(tol()).map_err(|e| format!("PROFILE {e:?}"))?;
        let ax = RevolveAxis { origin: p(x, 0.0), dir: Vec2::new(T::zero(), T::one()) };
        let t = turn.map_or(Revolution::Full, |b| Revolution::Partial(T::from_f64(b)));
        sweep::revolve(&vp, ax, t, tol()).map(|r| r.body.into_body()).map_err(|e| format!("REVOLVE {e:?}"))
    }));
    r.unwrap_or_else(|_| Err("PANIC".into()))
}
fn head(s: &str) -> String {
    s.chars().take(230).collect()
}
fn t3<T: Lane>(b: &Body<T>) -> Result<(), String> {
    catch_unwind(AssertUnwindSafe(|| T::t3(b).map_err(|e| format!("T3x{} {:?}", e.len(), e[0])))).unwrap_or_else(|_| Err("PANIC in t3".into()))
}
const TURNS: [Option<f64>; 5] = [None, Some(1.0), Some(4.0), Some(1e-3), Some(6.283)];
fn shapes<T: Decide>(x: f64, (a, c): (f64, f64)) -> Vec<(&'static str, Vec<ProfileLoop<T>>)> {
    vec![
        ("whole", vec![zone(x, (a, c), -FRAC_PI_2, FRAC_PI_2, 0.0)]),
        ("dome", vec![zone(x, (a, c), 0.0, FRAC_PI_2, 0.0)]),
        ("cap1.2", vec![zone(x, (a, c), 1.2, FRAC_PI_2, 0.0)]),
        ("most", vec![zone(x, (a, c), -1.3, FRAC_PI_2, 0.0)]),
        ("zone", vec![zone(x, (a, c), -0.6, 0.6, 0.0)]),
        ("hizone", vec![zone(x, (a, c), 0.4, 1.4, 0.0)]),
        ("bud", vec![zone(x, (a, c), -0.6, 0.9, 0.5 * a.min(c))]),
        ("bowl", vec![bowl(x, (a, c), (0.8 * a, 0.8 * c))]),
        ("ring", vec![ring(x, (a, c), 0.5, 0.5 * a)]),
    ]
}
fn sound<T: Lane>(radii: &[(f64, f64)], xs: &[f64], turns: &[Option<f64>], pose: bool) {
    let (mut n, mut ok) = (0, 0);
    for &(a, c) in radii {
        for &x in xs {
            for (i, (name, l)) in shapes::<T>(x, (a, c)).into_iter().enumerate() {
                for &t in turns {
                    n += 1;
                    let run = |r: (f64, f64), l: Vec<ProfileLoop<T>>| {
                        let _ = r;
                        rev(l, x, t).and_then(|b| {
                            let b = if pose {
                                let m = RigidMotion::rotation_about_axis(Point3::new(T::from_f64(0.3), T::from_f64(-0.2), T::from_f64(0.5)), UnitVec3::squared(Vec3::new(T::from_f64(1.0), T::from_f64(2.0), T::from_f64(-0.7))), T::from_f64(1.1)).unwrap();
                                topo::transform_rigid(&b, &m).map_err(|e| format!("MOVE {e:?}"))?
                            } else { b };
                            t3(&b)
                        })
                    };
                    match run((a, c), l.clone()) {
                        Ok(()) => ok += 1,
                        Err(e) => {
                            // the sphere's twins, at each of the two radii
                            let tw: Vec<_> = [a, c].iter().map(|&s| match run((s, s), shapes::<T>(x, (s, s)).remove(i).1) { Ok(()) => "ok".to_string(), Err(e) => e.chars().take(60).collect() }).collect();
                            println!("REFUSED {name} ({a:e},{c:e}) x={x} turn={t:?}: {} || twins a:{} c:{}", head(&e), tw[0], tw[1]);
                        }
                    }
                }
            }
        }
    }
    println!("SOUND {ok} of {n} pass, eps {:e}, pose {pose}, {}", eps(), core::any::type_name::<T>());
}
fn quiet() {
    std::panic::set_hook(Box::new(|_| {}));
}
const RATIOS: [(f64, f64); 12] = [
    (1.0, 100.0), (100.0, 1.0), (1.0, 30.0), (30.0, 1.0), (1.0, 3.0), (3.0, 1.0),
    (1.0, 1.01), (1.01, 1.0), (1.0, 1.0001), (1.0, 1.0 + 1e-6), (1.0 + 1e-7, 1.0), (1.0, 1.0 + 3e-8),
];
#[test]
fn sound_f64() {
    quiet();
    sound::<f64>(&RATIOS, &[0.0], &TURNS, false);
}
#[test]
fn sound_f64_pose() {
    quiet();
    sound::<f64>(&RATIOS, &[0.0, 60.0], &[None, Some(1.0)], true);
}
#[test]
fn sound_f64_scales() {
    quiet();
    let mut r = Vec::new();
    for s in [1e-3, 1e-2, 0.1, 5.0] {
        for q in [1.5, 10.0, 100.0] {
            r.push((s, s * q));
            r.push((s * q, s));
        }
    }
    sound::<f64>(&r, &[0.0], &[None, Some(1.0)], false);
}
#[test]
fn sound_f64_far() {
    quiet();
    sound::<f64>(&[(1.0, 1.5), (1.5, 1.0), (1.0, 5.0), (5.0, 1.0), (0.1, 1.0), (1.0, 0.1), (0.05, 5.0), (5.0, 0.05)], &[985.0], &[None, Some(1.0), Some(4.0)], false);
}
#[test]
fn sound_interval() {
    quiet();
    sound::<Interval>(&[(1.0, 100.0), (100.0, 1.0), (1.0, 1.5), (1.5, 1.0), (1.0, 1.0001)], &[0.0], &[None, Some(1.0)], false);
}
#[test]
fn sound_dual() {
    quiet();
    sound::<Dual64>(&[(1.0, 100.0), (100.0, 1.0), (1.0, 1.5), (1.5, 1.0), (1.0, 1.0001)], &[0.0], &[None, Some(1.0), Some(4.0)], false);
}
#[test]
fn sound_sym() {
    quiet();
    sound::<Sym<f64>>(&[(1.0, 100.0), (100.0, 1.0), (1.5, 1.0)], &[0.0], &[Some(1.0)], false);
}

/// Every spheroid slot of `b` replaced through `f`.
fn moved(b: &Body<f64>, f: impl Fn(geom::Frame<f64>, f64, f64) -> Surface<f64>) -> Body<f64> {
    let mut out = b.clone();
    let mut keys = Vec::new();
    for (_, r) in b.faces() {
        if !keys.contains(&r.surface) { keys.push(r.surface); }
    }
    for k in keys {
        match b.get_surface(k) {
            Ok(&Surface::Spheroid { frame, radii }) => out = out.with_surface_moved_for_tests(k, f(frame, radii.equatorial_radius(), radii.polar_radius())).unwrap(),
            Ok(&Surface::Sphere { frame, radius }) => out = out.with_surface_moved_for_tests(k, f(frame, radius.get(), radius.get())).unwrap(),
            _ => {}
        }
    }
    out
}
fn spheroid(frame: geom::Frame<f64>, a: f64, c: f64) -> Surface<f64> {
    if a == c { return Surface::Sphere { frame, radius: geom::Radius::fixture(a, tol()) }; }
    Surface::Spheroid { frame, radii: geom::SpheroidRadii::fixture(a, c, tol()) }
}
/// An edge k·ε off its spheroid: the surface is moved under the edges.
#[test]
fn unsound_edges_off() {
    quiet();
    let e = eps();
    let (mut n, mut bad) = (0, 0);
    for (a, c) in [(1.0, 100.0), (100.0, 1.0), (1.0, 10.0), (10.0, 1.0), (1.0, 1.5), (1.5, 1.0), (0.01, 1.0), (1.0, 0.01), (1e-3, 0.1), (0.1, 1e-3), (1e-4, 1e-2), (1e-2, 1e-4), (1.0, 1.0001)] {
        for (name, lo, hi) in [("dome", 0.0, FRAC_PI_2), ("zone", -0.6, 0.6), ("hizone", 0.4, 1.4), ("polecap", 1.5, FRAC_PI_2), ("whole", -FRAC_PI_2, FRAC_PI_2), ("polezone", 0.3, 1.56)] {
            for t in [None, Some(1.0)] {
                let Ok(b) = rev::<f64>(vec![zone(0.0, (a, c), lo, hi, 0.0)], 0.0, t) else { println!("no body {name} ({a},{c}) {t:?}"); continue };
                if t3(&b).is_err() { println!("base body refused {name} ({a},{c}) {t:?}"); continue; }
                for k in [1.5, 2.0, 3.0, 5.0, 9.0, 11.0, 20.0, -1.5, -2.0, -3.0, -5.0, -9.0, -11.0, -20.0] {
                    for (way, m) in [
                        ("a", moved(&b, |f, a, c| spheroid(f, a + k * e, c))),
                        ("c", moved(&b, |f, a, c| spheroid(f, a, c + k * e))),
                        ("up", moved(&b, |f, a, c| spheroid(geom::Frame::new(f.origin() + f.axis() * (k * e), f.axis(), f.u_ref()), a, c))),
                        ("side", moved(&b, |f, a, c| spheroid(geom::Frame::new(f.origin() + f.u_ref() * (k * e), f.axis(), f.u_ref()), a, c))),
                    ] {
                        // the true greatest distance of the body's edges and vertices off the moved wall
                        n += 1;
                        let worst = worst_off(&m, a, c);
                        if worst > 1.001 * e && t3(&m).is_ok() {
                            bad += 1;
                            println!("PASSED {name} ({a:e},{c:e}) {t:?} {way} k={k}: truth off = {:.3} eps", worst / e);
                        }
                    }
                }
            }
        }
    }
    println!("UNSOUND edges off: {n} tried, {bad} passed, eps {e:e}");
}
/// Distance of a point to a spheroid by Newton on the parametric angle from many starts.
fn dist(a: f64, c: f64, r: f64, z: f64) -> f64 {
    let at = |t: f64| (r - a * t.cos()).hypot(z - c * t.sin());
    let mut best = f64::INFINITY;
    let mut mid = 0.0;
    let mut half = PI;
    // start near the angle of the point itself
    let t0 = (z / c).atan2(r / a);
    for (m0, h0) in [(0.0, PI), (t0, 1e-2), (t0, 1e-4)] {
        mid = m0; half = h0;
        for _ in 0..14 {
            let s = half / 40.0;
            mid = (-40..=40).map(|k| mid + s * f64::from(k)).min_by(|x, y| at(*x).total_cmp(&at(*y))).unwrap();
            half = 2.0 * s;
        }
        best = f64::min(best, at(mid));
    }
    let _ = (mid, half);
    best
}
fn worst_off(b: &Body<f64>, _a: f64, _c: f64) -> f64 {
    let mut w = 0.0f64;
    for (f, r) in b.faces() {
        let (frame, a, c) = match b.get_surface(r.surface) {
            Ok(&Surface::Spheroid { frame, radii }) => (frame, radii.equatorial_radius(), radii.polar_radius()),
            Ok(&Surface::Sphere { frame, radius }) => (frame, radius.get(), radius.get()),
            _ => continue,
        };
        for (e, rec) in b.edges() {
            let touches = b.half_edge_faces_of(e).into_iter().any(|g| g == f);
            if !touches { continue; }
            let cur = b.get_curve_geom(rec.curve).unwrap().certified().unwrap();
            let (t0, t1) = cur.params();
            for i in 0..=8 {
                let q = cur.carrier().eval(t0 + (t1 - t0) * f64::from(i) / 8.0);
                let (x, y, h) = frame.local(q);
                w = w.max(dist(a, c, x.hypot(y), h));
            }
        }
    }
    w
}
trait FacesOf { fn half_edge_faces_of(&self, e: topo::EdgeKey) -> Vec<topo::FaceKey>; }
impl FacesOf for Body<f64> {
    fn half_edge_faces_of(&self, e: topo::EdgeKey) -> Vec<topo::FaceKey> {
        let r = self.get_edge(e).unwrap();
        [r.he_plus, r.he_minus].into_iter().map(|h| self.get_loop(self.get_half_edge(h).unwrap().parent_loop).unwrap().face).collect()
    }
}
#[test]
fn unsound_flips() {
    quiet();
    let (mut n, mut bad) = (0, 0);
    for (a, c) in RATIOS {
        for (name, l) in shapes::<f64>(0.0, (a, c)) {
            for t in [None, Some(1.0), Some(4.0)] {
                let Ok(b) = rev(l.clone(), 0.0, t) else { continue };
                if t3(&b).is_err() { continue }
                for (f, _) in b.faces() {
                    let Some(m) = b.flipped_face_sense_for_tests(f, tol()) else { continue };
                    n += 1;
                    if t3(&m).is_ok() { bad += 1; println!("PASSED flip {name} ({a},{c}) {t:?} {:?}", b.face_surface(f).unwrap().kind()); }
                }
            }
        }
    }
    println!("UNSOUND flips {n} tried {bad} passed");
}
fn emb(b: &Body<f64>) -> String {
    let r = catch_unwind(AssertUnwindSafe(|| {
        let Ok(of) = topo::geometric(b, tol()) else { return "not at rest".to_string() };
        let bud = topo::clearance::Budgets { max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 };
        let fs = b.faces().map(|(f, _)| f).collect();
        head(&format!("{:?}", topo::clearance::embedded(&of, fs, Band::linear(tol()).unwrap(), bud).verdict))
    }));
    r.unwrap_or("PANIC".into())
}
/// A bowl whose inner wall comes through its outer one near the pole: a sound
/// bowl with every scalar of the inner polar radius restated.
#[test]
fn unsound_bowls() {
    quiet();
    let e = eps();
    for (a, c) in [(1.0, 1.5), (1.5, 1.0), (1.0, 10.0), (10.0, 1.0), (1.0, 50.0), (50.0, 1.0)] {
        for t in [None, Some(1.0)] {
            let d0 = 0.7123 * c;
            let b = match rev::<f64>(vec![bowl(0.0, (a, c), (0.83 * a, d0))], 0.0, t) { Ok(b) => b, Err(e) => { println!("no bowl ({a},{c}) {t:?} {}", head(&e)); continue } };
            println!("bowl ({a},{c}) {t:?}: t3 {:?} emb {}", t3(&b).map_err(|e| head(&e)), emb(&b));
            for k in [-100.0, -20.0, -2.0, 0.0, 2.0, 5.0, 20.0, 100.0, 1e6] {
                let d1 = c + k * e;
                let mut m = b.clone();
                let near = |x: f64| (x.abs() - d0).abs() < 1e-12 * d0.max(1.0);
                topo::test_support::restate_geometry(&mut m, |_, x| if near(x) { d1.copysign(x) } else { x });
                println!("   inner pole {k} eps past: t3 {:?} | emb {}", t3(&m).map_err(|e| head(&e)), emb(&m));
            }
        }
    }
}
#[test]
fn emb_sound() {
    quiet();
    for (a, c) in [(1.0, 1.0), (1.0, 1.5), (1.5, 1.0), (1.0, 30.0), (30.0, 1.0), (1.0, 100.0), (100.0, 1.0)] {
        for (name, l) in shapes::<f64>(0.0, (a, c)) {
            for t in [None, Some(1.0), Some(4.0)] {
                let Ok(b) = rev(l.clone(), 0.0, t) else { println!("nobody {name}"); continue };
                let at = std::time::Instant::now();
                let v = emb(&b);
                println!("EMB {name} ({a},{c}) {t:?} {:.2}s {}", at.elapsed().as_secs_f64(), v);
            }
        }
    }
}
/// Thin faces: how much room between a face's edges, in eps, before a
/// spheroid's body passes, beside its sphere's.
#[test]
fn thin() {
    quiet();
    let e = eps();
    for (a, c) in [(1.0, 1.0), (1.0, 2.0), (2.0, 1.0), (1.0, 10.0), (10.0, 1.0), (1.0, 100.0), (100.0, 1.0)] {
        for (what, v0) in [("equator", 0.0), ("mid", 0.7), ("nearpole", 1.3)] {
            for turn in [None, Some(1.0)] {
                let mut row = String::new();
                for w in [12.0, 30.0, 100.0, 300.0, 990.0, 1010.0, 3000.0, 1e4, 1e5, 1e6] {
                    // the zone's own meridian length is w eps
                    let speed = (a * f64::sin(v0)).hypot(c * f64::cos(v0));
                    let dv = w * e / speed;
                    let r = rev::<f64>(vec![zone(0.0, (a, c), v0, v0 + dv, 0.0)], 0.0, turn).and_then(|b| t3(&b));
                    row += &match r { Ok(()) => format!(" {w}:ok"), Err(e) => format!(" {w}:[{}]", e.chars().take(170).collect::<String>()) };
                }
                println!("THIN zone {what} ({a},{c}) {turn:?}:{row}");
            }
        }
        // a wall with a bore: two loops on an annular dome near its pole and near its rim
        for w in [12.0, 100.0, 990.0, 1e4, 1e5] {
            let th = w * e / a;
            let r = rev::<f64>(vec![zone(0.0, (a, c), -0.6, 0.6, 0.0)], 0.0, Some(th)).and_then(|b| t3(&b));
            println!("THIN wedge ({a},{c}) {w} eps wide: {:?}", r.map_err(|e| head(&e)));
        }
        // a dome whose rim is w eps from its pole
        for w in [12.0, 100.0, 990.0, 1e4, 1e5, 1e6] {
            let r = rev::<f64>(vec![zone(0.0, (a, c), FRAC_PI_2 - w * e / a, FRAC_PI_2, 0.0)], 0.0, None).and_then(|b| t3(&b));
            println!("THIN cap ({a},{c}) {w} eps about the pole: {:?}", r.map_err(|e| head(&e)));
        }
    }
}

fn finds(b: &Body<f64>) -> String {
    match catch_unwind(AssertUnwindSafe(|| topo::validate_geometric(b, tol()))) {
        Ok(Ok(())) => "PASSES".into(),
        Ok(Err(e)) => { let mut v: Vec<String> = e.iter().map(|e| format!("{e:?}").split([' ', '{', '(']).next().unwrap().to_string()).collect(); v.sort(); v.dedup(); v.join("+") }
        Err(_) => "PANIC".into(),
    }
}
/// A thin zone's wall turned to its complement: which checks see it, on a
/// sphere and on the spheroids.
#[test]
fn thin_flip() {
    quiet();
    let e = eps();
    for (a, c) in [(1.0, 1.0), (1.0, 10.0), (1.0, 100.0), (100.0, 1.0)] {
        for v0 in [0.0, 0.7] {
            for w in [20.0, 200.0, 2000.0, 1e5, 1e6, 1e7] {
                let speed = (a * f64::sin(v0)).hypot(c * f64::cos(v0));
                let b = match rev::<f64>(vec![zone(0.0, (a, c), v0, v0 + w * e / speed, 0.0)], 0.0, None) { Ok(b) => b, Err(x) => { println!("FLIPT ({a},{c}) v{v0} {w}: no body {}", head(&x)); continue } };
                let wall = b.faces().map(|(f, _)| f).find(|&f| matches!(b.face_surface(f).unwrap().kind(), geom::SurfaceKind::Spheroid | geom::SurfaceKind::Sphere)); let Some(wall) = wall else { println!("FLIPT ({a},{c}) v{v0} {w}eps: wall is flat, no curved face"); continue };
                let m = b.flipped_face_sense_for_tests(wall, tol()).unwrap();
                println!("FLIPT ({a},{c}) v{v0} {w}eps: sound {} | flipped {}", finds(&b), finds(&m));
            }
        }
    }
}
/// A hollow body: an outer spheroid and a cavity shell of its own, then the
/// cavity broken out.
#[test]
fn unsound_cavity() {
    quiet();
    let e = eps();
    for (a, c) in [(1.0, 1.0), (1.0, 1.5), (1.5, 1.0), (1.0, 10.0), (10.0, 1.0), (1.0, 50.0), (50.0, 1.0)] {
        let (b0, d0) = (0.71 * a, 0.73 * c);
        let l = RawLoop::new([
            (p(0.0, -c), arc((0.0, 0.0), (a, c), PI)),
            (p(0.0, c), Segment::Line),
            (p(0.0, d0), if a == c { arc((0.0, 0.0), (d0, d0), -PI) } else { arc((0.0, 0.0), (b0, d0), -PI) }),
            (p(0.0, -d0), Segment::Line),
        ]);
        let b0 = if a == c { d0 } else { b0 };
        let b = match rev::<f64>(vec![l], 0.0, None) { Ok(b) => b, Err(x) => { println!("CAV ({a},{c}) no body {}", head(&x)); continue } };
        println!("CAV ({a},{c}) shells {} : {} | emb {}", b.shells().count(), finds(&b), emb(&b));
        for (way, k) in [("polar", 1.0), ("polar", 20.0), ("polar", 1e3), ("polar", 1e6), ("polar", 1e8), ("equator", 20.0), ("equator", 1e6), ("equator", 1e8), ("both", 1e6)] {
            let mut m = b.clone();
            let (d1, b1) = (c + k * e, a + k * e);
            topo::test_support::restate_geometry(&mut m, |_, x| {
                if way != "equator" && (x.abs() - d0).abs() < 1e-12 * d0 { d1.copysign(x) }
                else if way != "polar" && (x.abs() - b0).abs() < 1e-12 * b0 { b1.copysign(x) }
                else { x }
            });
            println!("   {way} {k} eps past: {} | emb {}", finds(&m), emb(&m));
        }
    }
}
/// Time of the final check beside the sphere twin's.
fn cost<T: Lane>(turn: Option<f64>) {
    for (name, i) in [("whole", 0), ("dome", 1), ("zone", 4), ("bud", 6), ("bowl", 7)] {
        let mut row = String::new();
        for r in [(1.0, 1.0), (1.0, 1.5), (1.5, 1.0), (1.0, 10.0), (10.0, 1.0)] {
            let b = match rev::<T>(shapes::<T>(0.0, r).remove(i).1, 0.0, turn) { Ok(b) => b, Err(e) => { row += &format!(" {r:?}: no body {}", head(&e)); continue } };
            let mut ms = f64::INFINITY;
            for _ in 0..2 {
                let at = std::time::Instant::now();
                let ok = t3(&b).is_ok();
                assert!(ok);
                ms = ms.min(at.elapsed().as_secs_f64() * 1e3);
            }
            row += &format!(" {r:?}: {ms:.1}ms");
        }
        println!("COST {} {name} {turn:?}:{row}", core::any::type_name::<T>());
    }
}
#[test]
fn cost_f64() { quiet(); cost::<f64>(None); cost::<f64>(Some(1.0)); }
#[test]
fn cost_iv() { quiet(); cost::<Interval>(None); cost::<Interval>(Some(1.0)); }
#[test]
fn cost_dual() { quiet(); cost::<Dual64>(None); cost::<Dual64>(Some(1.0)); }
#[test]
fn cost_sym() { quiet(); cost::<Sym<f64>>(None); }
#[test]
fn cost_symi() { quiet(); cost::<Sym<Interval>>(None); }

/// The cavity shell slid along the axis until it breaks out at the pole, on
/// the spheroid and on its sphere twin alike.
#[test]
fn unsound_cavity_slid() {
    quiet();
    let e = eps();
    for (a, c, b, d) in [(1.0, 1.0, 0.71, 0.71), (1.0, 1.5, 0.66, 0.97), (1.5, 1.0, 0.97, 0.66)] {
        let s0 = 0.013;
        let inner = if b == d { arc((0.0, s0), (b, b), -PI) } else { arc((0.0, s0), (b, d), -PI) };
        let l = RawLoop::new([(p(0.0, -c), arc((0.0, 0.0), (a, c), PI)), (p(0.0, c), Segment::Line), (p(0.0, s0 + d), inner), (p(0.0, s0 - d), Segment::Line)]);
        let body = match rev::<f64>(vec![l], 0.0, None) { Ok(b) => b, Err(x) => { println!("SLID ({a},{c}) no body {}", head(&x)); continue } };
        println!("SLID ({a},{c}): {}", finds(&body));
        for k in [-20.0, -2.0, 0.0, 2.0, 20.0, 100.0, 1e6, 1e8] {
            let s1 = c - d + k * e;
            let mut m = body.clone();
            let table = [(s0, s1), (s0 + d, s1 + d), (s0 - d, s1 - d)];
            topo::test_support::restate_geometry(&mut m, |_, x| table.iter().find(|(p, _)| (x - p).abs() < 1e-12).map_or(x, |t| t.1));
            println!("   ({a},{c}) cavity {k} eps past the pole: {}", finds(&m));
        }
    }
}
