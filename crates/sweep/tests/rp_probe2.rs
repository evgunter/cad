mod rp {
use super::*;
use geom_brep::curve_pair::{apart_past_ends, EdgeOnFace, Span, SpanEnd};
use geom_core::{Point2, Vec3, Tol, Size, UnitVec3};
use geom::Frame as F3;
use profile::{End, ProfileLoop, Start, start};
use sweep::Revolution;
use sweep::test_support::{at_rest, extruded, sketch_from_axes, lofted_cylinder, revolved_about_y_at};
use topo::{AtRestBody, BooleanOp, BooleanResult};
use std::sync::Arc;
type Solid = AtRestBody<f64>;
fn off(on: bool) { topo::PROBE_OFF.store(on, std::sync::atomic::Ordering::Relaxed); }
fn esc() -> f64 { Band::linear(tol()).unwrap().escalate() }
fn sel(what: &str) -> bool { std::env::var("ONLY").map_or(true, |o| what.contains(&o)) }
fn turned(at: &[(f64, f64, f64)]) -> Solid {
    let o = at.iter().map(|&(r, y, b)| (Point2::new(r, y), b)).collect();
    at_rest(&revolved_about_y_at(o, Revolution::Full, tol()), tol())
}
fn cut(op: BooleanOp, a: &Solid, b: &Solid) -> String {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol()))) {
        Err(_) => "PANIC".into(), Ok(Ok(BooleanResult::Body(_))) => "ok".into(), Ok(Ok(_)) => "empty".into(),
        Ok(Err(e)) => { let d = format!("{e:?}"); d.chars().take(300).collect() }
    }
}
/// a fin's outline: r, h, x0 in the units of `s`
fn fin(r: f64, h: f64, x0: f64, s: f64, foot: f64) -> Option<ProfileLoop<f64>> {
    let t = tol(); let (r, h, x0) = (r * s, h * s, x0 * s);
    let x = r - (r * r - h * h).sqrt();
    let l = start(Point2::new(x0 + x, foot * s + h)).angle(PI, t).ok()?.line(x, t).ok()?.turn(FRAC_PI_2, t).ok()?.line(h, t).ok()?.cusp().arc_to(End { p: Start }, t).ok()?;
    Some(l.into())
}
/// sweep fins into `wall` from `at` along `along`, `up` across.
fn fins(name: &str, wall: &Solid, at: Point3<f64>, along: Vec3<f64>, up: Vec3<f64>, s: f64, deep: f64, tally: &mut Vec<String>) {
    if !sel(name) { return }
    let (mut okoff, mut okon, mut n) = (0, 0, 0);
    for r in [0.3f64, 1.0, 3.0, 30.0] { for h in [0.05f64, 0.25, 0.9] { if h >= r { continue }
        for x0 in [0.0, 0.1] {
            let x = (r - (r * r - h * h).sqrt()) * s; if x < 5.0 * esc() { continue }
            let made = std::panic::catch_unwind(|| fin(r, h, x0, s, -0.5 * h).map(|l| at_rest(&extruded(sketch_from_axes(at, up.cross(along), up, tol()), vec![l], deep, tol()), tol())));
            let Ok(Some(tool)) = made else { continue };
            for (o, op) in [("sub", BooleanOp::Subtract), ("int", BooleanOp::Intersect), ("uni", BooleanOp::Union)] {
                off(true); let was = cut(op, wall, &tool); off(false); let is = cut(op, wall, &tool);
                n += 1; okoff += (was == "ok") as i32; okon += (is == "ok") as i32;
                if was != is { println!("CHANGED {name} r{r} h{h} x0 {x0} {o}: was [{was:.200}] is [{is}]"); }
                else if is.contains("ResultInvalid") { println!("both invalid {name} r{r} h{h} x0 {x0} {o}: {is:.300}"); }
            }
        } } }
    println!("FINS {name}: of {n}, off {okoff} finish, on {okon}"); let _ = tally;
}
fn ax() -> (Vec3<f64>, Vec3<f64>) { let (s, c) = 37f64.to_radians().sin_cos(); (Vec3::new(c, 0.0, -s), Vec3::unit_y()) }
#[test]
fn q1_more_walls() {
    let mut t = Vec::new(); let (al, up) = ax(); let o = Point3::origin();
    for s in [1.0, 1e-2, 1e-3] {
        let p = |v: &[(f64, f64, f64)]| turned(&v.iter().map(|&(x, y, b)| (x * s, y * s, b)).collect::<Vec<_>>());
        fins(&format!("rod s{s}"), &p(&[(0.0, -1.0, 0.0), (1.0, -1.0, 0.0), (1.0, 1.0, 0.0), (0.0, 1.0, 0.0)]), o, al, up, s, 4.0 * s, &mut t);
        fins(&format!("ball s{s}"), &p(&[(0.0, -1.2, 1.0), (0.0, 1.2, 0.0)]), o, al, up, s, 4.0 * s, &mut t);
        fins(&format!("cone s{s}"), &p(&[(1.2, -1.0, 0.0), (0.4, 1.0, 0.0), (0.0, 1.0, 0.0), (0.0, -1.0, 0.0)]), o, al, up, s, 4.0 * s, &mut t);
        fins(&format!("nearapex s{s}"), &p(&[(1.2, -1.0, 0.0), (0.0, 1.0, 0.0), (0.0, -1.0, 0.0)]), o + up * (0.55 * s), al, up, 0.4 * s, 4.0 * s, &mut t);
        // a torus from inside its tube and out, through its outer half
        fins(&format!("donut s{s}"), &p(&[(1.0, 0.0, 1.0), (3.0, 0.0, 1.0)]), o + al * (2.0 * s), al, up, 0.8 * s, 4.0 * s, &mut t);
        fins(&format!("fat s{s}"), &p(&[(0.02, 0.0, 1.0), (2.02, 0.0, 1.0)]), o + al * (1.02 * s), al, up, 0.8 * s, 4.0 * s, &mut t);
        fins(&format!("thin s{s}"), &p(&[(2.9, 0.0, 1.0), (3.1, 0.0, 1.0)]), o + al * (3.0 * s), al, up, 0.08 * s, 4.0 * s, &mut t);
        fins(&format!("donutin s{s}"), &p(&[(1.0, 0.0, 1.0), (3.0, 0.0, 1.0)]), o + al * (2.0 * s), al * -1.0, up, 0.8 * s, 1.9 * s, &mut t);
    }
}
fn say<T>(name: &str, f: impl FnOnce() -> T + std::panic::UnwindSafe) -> Option<T> { match std::panic::catch_unwind(f) { Ok(t) => Some(t), Err(_) => { println!("NO BODY {name}"); None } } }
fn lofts() -> Vec<(&'static str, Body<f64>)> {
    use sweep::test_support as ts;
    let t = tol(); let mut v = Vec::new();
    let mut add = |n, f: &dyn Fn() -> Body<f64>| if let Some(b) = say(n, std::panic::AssertUnwindSafe(f)) { v.push((n, b)) };
    add("lofted rod", &|| lofted_cylinder(2.0, t));
    add("loft prism", &|| ts::loft_prism(t));
    add("elbow", &|| ts::swept_elbow(t));
    add("rect to circle", &|| { let (s, p) = ts::rectangle_to_split_circle(20.0); sweep::loft_body::<f64>(&s, &p, &sweep::LoftMatch::InOrder, 1, t).unwrap().body.into_body() });
    add("rect to circle fan", &|| { let (s, p, m) = ts::rectangle_to_circle(4.0, 10.0); sweep::loft_body::<f64>(&s, &p, &m, 1, t).unwrap().body.into_body() });
    add("spheroid", &|| ts::spheroid_zone((1.0, 2.0), (-0.9, 0.9), Revolution::Full, t));
    add("flat spheroid", &|| ts::spheroid_zone((2.0, 0.6), (-0.9, 0.9), Revolution::Full, t));
    add("lemon", &|| revolved(&[(0.0, -1.0, 0.5), (0.0, 1.0, 0.0)]));
    add("leaned disc", &|| { use sweep::test_support::shear; let p = crate::one_region_rows::tol(); let _ = p;
        let sk = ts::sketch_at(0.0); let lp = profile::test_support::bulge_loop(vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 1.0)]);
        let pr = profile::Profile::new(sk, vec![lp]).validate(t).unwrap();
        sweep::extrude(&pr, sweep::Extrusion::Vector(Vec3::new(1.4, -0.4, 1.0)), t).unwrap().body.into_body() });
    v
}
#[test]
fn q2_loft_fins() {
    let mut t = Vec::new();
    for (name, body) in lofts() {
        if name.contains("lemon") || name.contains("spheroid") { continue }
        let Some(solid) = say(name, std::panic::AssertUnwindSafe(|| at_rest(&body, tol()))) else { continue };
        for (k, (face, _)) in body.faces().enumerate() {
            let surf = body.face_surface(face).unwrap();
            if matches!(surf, Surface::Plane { .. }) { continue }
            let Some((c, w)) = patch(&body, face) else { println!("no patch {name} {k}"); continue };
            let p = surf.eval(c.0, c.1); let (du, dv) = tangents(surf, c);
            let n = du.cross(dv).normalize(); let up = dv.normalize(); let size = (du.norm() * w.0).min(dv.norm() * w.1);
            // the tool starts under the surface by half its size, on both sides
            for side in [1.0, -1.0] {
                fins(&format!("{name} f{k} {side}"), &solid, p - n * (side * 0.5 * size), n * side, up, 0.4 * size, 60.0 * size, &mut t);
            }
        }
    }
}
fn tangents(s: &Surface<f64>, c: (f64, f64)) -> (Vec3<f64>, Vec3<f64>) {
    let h = 1e-6; ((s.eval(c.0 + h, c.1) - s.eval(c.0 - h, c.1)) * (0.5 / h), (s.eval(c.0, c.1 + h) - s.eval(c.0, c.1 - h)) * (0.5 / h))
}
/// middle and widths of the face's own stretch of its chart, off its loops' images or its points
fn patch(body: &Body<f64>, face: FaceKey) -> Option<((f64, f64), (f64, f64))> {
    let LoopBoundary::Cycle { first } = body.get_loop(body.get_face(face)?.outer)?.boundary else { return None };
    let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    for he in body.loop_cycle(first)? {
        let e = body.get_half_edge(he)?.edge; let c = body.get_curve_geom(body.get_edge(e)?.curve)?.certified()?; let (a, b) = c.params();
        let img = body.pcurve(he)?;
        for k in 0..=20 { let q = img.pcurve().eval(a + (b - a) * k as f64 / 20.0); lo = (lo.0.min(q.x), lo.1.min(q.y)); hi = (hi.0.max(q.x), hi.1.max(q.y)); }
    }
    let w = (hi.0 - lo.0, hi.1 - lo.1); if !(w.0 > 0.0 && w.1 > 0.0) { return None }
    Some((((lo.0 + hi.0) * 0.5 + 0.03 * w.0, (lo.1 + hi.1) * 0.5 + 0.02 * w.1), w))
}
struct Rng(u64);
impl Rng { fn f(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 } fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() } fn l(&mut self, a: f64, b: f64) -> f64 { (self.r(a.ln(), b.ln())).exp() } }
/// a window of three drawn sides, corners `map(0,0)`, `map(0,1)`, `map(x(1),1)`
fn plant3(body: &mut Body<f64>, face: FaceKey, sides: [&dyn Fn(f64) -> Point3<f64>; 3]) -> Result<(), String> {
    let p = [sides[0](0.0), sides[0](1.0), sides[1](1.0)];
    let LoopBoundary::Cycle { first } = body.get_loop(body.get_face(face).unwrap().outer).unwrap().boundary else { return Err("loop".into()) };
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let e = |x: String| x;
    let strut = body.mev_line(fan(first), p[0], tol()).map_err(|x| e(format!("{x:?}")))?;
    let c0 = drawn(body, face, sides[0]); let a = body.mev(fan(strut.he_minus), p[1], c0, tol()).map_err(|x| e(format!("{x:?}")))?;
    let c1 = drawn(body, face, sides[1]); let b = body.mev(fan(a.he_minus), p[2], c1, tol()).map_err(|x| e(format!("{x:?}")))?;
    let c2 = drawn(body, face, sides[2]);
    let c = body.mef(MefSite::Chords { he1: a.he_plus, he2: b.he_minus }, c2, FaceSurface::Inherit, tol()).map_err(|x| e(format!("{x:?}")))?;
    body.kemr(strut.he_plus, strut.he_minus).map_err(|x| e(format!("{x:?}")))?;
    for k in [a.edge, b.edge, c.edge] { body.describe_at_rest(k, tol()).map_err(|x| e(format!("{x:?}")))?; }
    topo::mint_pcurves(body, tol()).map_err(|x| e(format!("{x:?}")))?; Ok(())
}
fn gap(kind: usize, g: &mut Rng, e: f64, room: f64) -> Option<(String, Box<dyn Fn(f64) -> f64>)> {
    // in metres
    Some(match kind {
        0 => { let c = g.l(30.0 * e, room); (format!("good t2 {c:e}"), Box::new(move |t| c * t * t)) }
        1 => { let c = g.l(30.0 * e, room); (format!("good t3 {c:e}"), Box::new(move |t| c * t * t * t)) }
        2 => { let c = g.l(30.0 * e, room); let k = g.r(0.0, 0.9); (format!("good wavy {c:e} {k}"), Box::new(move |t| c * t * t * (1.0 + k * (9.0 * t).sin()))) }
        3 => { let s = g.l(3e-3, 0.8); let d = g.l(1.3, 1e4) * e; let a = d * 6.75 / s.powi(3); if a * (1.0 - s) > room || a * (1.0 - s) < 2.0 * e { return None }
            (format!("bad cross at {s:e} hump {:.2}e", d / e), Box::new(move |t| a * t * t * (t - s))) }
        4 => { let s = g.l(3e-3, 0.4); let u = s + g.r(0.1, 0.5); let d = g.l(1.3, 1e3) * e; let a = d * 6.75 / s.powi(3) / u;
            if a > 4.0 * room { return None }
            let f = move |t: f64| a * t * t * (t - s) * (t - u); let low = (0..=400).map(|k| f(k as f64 / 400.0)).fold(0.0, f64::min); if low > -1.3 * e { return None }
            (format!("bad twice at {s:e},{u:.3} hump {:.2}e back {:.2}e", d / e, -low / e), Box::new(f)) }
        6 | 7 => { let upto = g.r(0.15, 0.6); let c = e / upto.powi(3); let w = g.r(0.012, 0.05) * upto / 0.3; let m = g.r(2.2 * w, upto - w); let h = g.l(1.4, 8.0) * e; let sg = if g.f() < 0.85 { -1.0 } else { 1.0 };
            let bump = move |t: f64| { let x = (t - m) / w; if x.abs() < 1.0 { (1.0 - x * x).powi(3) } else { 0.0 } };
            (format!("{} hidden bump {:.2}e at {m:.3} wide {w:.3} till {upto:.2}", if sg < 0.0 { "bad" } else { "return" }, h / e), Box::new(move |t| c * t * t * t + sg * h * bump(t))) }
        _ => { let s = g.l(3e-3, 0.8); let d = g.l(0.01, 0.9) * e; let a = d * 6.75 / s.powi(3); if a * (1.0 - s) > room || a * (1.0 - s) < 30.0 * e { return None }
            (format!("shallow cross at {s:e} hump {:.2}e", d / e), Box::new(move |t| a * t * t * (t - s))) }
    })
}
#[test]
fn q3_planted() {
    let e = esc(); let mut g = Rng(0x1234567);
    let rounds: usize = std::env::var("N3").ok().and_then(|n| n.parse().ok()).unwrap_or(12);
    let mut all: Vec<(String, Body<f64>)> = lofts().into_iter().map(|(n, b)| (n.to_string(), b)).collect();
    all.extend(round_walls::<f64>().into_iter().map(|w| (w.name.to_string(), w.body)));
    all.push(("small donut".into(), revolved(&[(0.299, 0.0, 1.0), (0.301, 0.0, 1.0)])));
    all.push(("small ball".into(), revolved(&[(0.0, -1e-3, 1.0), (0.0, 1e-3, 0.0)])));
    all.push(("fat donut".into(), revolved(&[(0.01, 0.0, 1.0), (2.01, 0.0, 1.0)])));
    for (name, mut body) in all {
        if !sel(&name) { continue }
        let _ = topo::mint_pcurves(&mut body, tol());
        let faces: Vec<_> = body.faces().map(|(f, _)| f).collect();
        let base_ok = topo::validate_geometric_structural(&body, tol());
        for (k, face) in faces.into_iter().enumerate().take(6) {
            let surf = body.face_surface(face).unwrap().clone(); if matches!(surf, Surface::Plane { .. }) { continue }
            let Some((c, w)) = patch(&body, face) else { println!("no patch {name} {k}"); continue };
            let (du, dv) = tangents(&surf, c);
            let (mut good, mut lost, mut caught, mut missed, mut shallow, mut nob) = (0, 0, 0, 0, 0, 0);
            let mut mirror = 1.0; let mut found_way = false;
            // which way round the window has to be walked
            for m in [1.0, -1.0] {
                let map = |x: f64, y: f64| surf.eval(c.0 + m * x * 0.15 * w.0, c.1 + (y - 0.5) * 0.3 * w.1);
                let mut b = body.clone();
                if let Err(x) = plant3(&mut b, face, [&|t| map(0.0, t), &|t| map(-t, 1.0), &|t| map(-t, t)]) { println!("{name} {k} cannot plant {x:.200}"); break }
                let f: Vec<_> = topo::validate_geometric_structural(&b, tol()).err().unwrap_or_default();
                if f.len() <= base_ok.as_ref().err().map_or(0, |v| v.len()) { mirror = m; found_way = true; break }
                if m < 0.0 { println!("{name} {k} neither way: {:.300}", format!("{f:?}")); }
            }
            if !found_way { continue }
            for i in 0..rounds * 6 {
                let turned = g.f() < 0.5; let (wx, wy) = if turned { (0.3 * w.1, 0.3 * w.0) } else { (0.3 * w.0, 0.3 * w.1) };
                let unit = if turned { dv.norm() } else { du.norm() };
                let Some((what, f)) = gap(if std::env::var("HIDDEN").is_ok() { 6 } else { i % 6 }, &mut g, e, unit * wx * 0.5) else { continue };
                let sg = if turned { -mirror } else { mirror };
                let map = |x: f64, y: f64| if turned { surf.eval(c.0 + (y - 0.5) * wy, c.1 + sg * x) } else { surf.eval(c.0 + sg * x, c.1 + (y - 0.5) * wy) };
                let end = f(1.0); let f = |t: f64| f(t) * end.signum() / unit; let end = f(1.0);
                let mut b = body.clone();
                if let Err(x) = plant3(&mut b, face, [&|t| map(0.0, t), &|t| map(-end * t, 1.0), &|t| map(-f(t), t)]) { nob += 1; if nob == 1 { println!("{name} {k} cannot plant {what}: {x:.200}") } continue }
                let errs = topo::validate_geometric_structural(&b, tol()).err().unwrap_or_default();
                let mine: Vec<_> = errs.iter().filter(|x| matches!(x, ValidationError::LoopCrossesItself { .. } | ValidationError::LoopSelfMeetingUndecided { .. } | ValidationError::RingMeetsOuter { .. })).collect();
                let hid = errs.iter().any(|x| format!("{x:?}").contains("Orientation") || format!("{x:?}").contains("Certification"));
                match if std::env::var("HIDDEN").is_err() { i % 6 } else if what.starts_with("bad") { 3 } else { 5 } { 0..=2 => { good += 1; if !mine.is_empty() { lost += 1; println!("LOST {name} f{k} turned {turned} {what}: {:.300}", format!("{mine:?}")); } }
                    3 | 4 => if mine.is_empty() { missed += 1; println!("MISSED {name} f{k} turned {turned} {what} (other refusal {hid}): {:.300}", format!("{errs:?}")); } else { caught += 1 },
                    _ => shallow += (mine.is_empty()) as i32 }
            }
            println!("PLANT {name} f{k} {:?}: good {good} lost {lost}; bad caught {caught} missed {missed}; shallow passed {shallow}; not planted {nob}", surf.kind());
        }
    }
}
/// Pairs on analytic surfaces, at every size against the band.
#[test]
fn q4_pairs() {
    let band = Band::linear(tol()).unwrap(); let e = band.escalate(); let t0 = tol();
    let fr = F3::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let rounds: usize = std::env::var("N").ok().and_then(|n| n.parse().ok()).unwrap_or(20000);
    let mut g = Rng(std::env::var("SEED").ok().and_then(|n| n.parse().ok()).unwrap_or(0x9E3779B97F4A7C15));
    let mut tally: std::collections::BTreeMap<String, [i32; 6]> = Default::default();
    for i in 0..rounds {
        let big = [30.0 * e, 100.0 * e, 1e3 * e, 1e5 * e, 1.0, 0.01][(g.f() * 6.0) as usize]; if big < 25.0 * e { continue }
        let kind = (g.f() * 8.0) as usize;
        let rad = |r: f64| geom::Radius::fixture(r, t0);
        let (name, surf, c, least) = match kind {
            0 => ("cylinder", Surface::Cylinder { frame: fr, radius: rad(big) }, (g.r(0.0, 6.0), 0.0), big),
            1 => ("sphere", Surface::Sphere { frame: fr, radius: rad(big) }, (g.r(0.0, 6.0), g.r(-1.2, 1.2)), big),
            2 => { let rr = big * g.r(1.5, 20.0); ("torus", Surface::Torus { frame: fr, ring: geom::RingTorus::fixture(rr, big, t0) }, (g.r(0.0, 6.0), g.r(-3.0, 3.0)), big.min(rr - big)) }
            3 => { let small = big * g.r(0.02, 0.3); if small < 20.0 * e { continue } ("fat torus", Surface::Torus { frame: fr, ring: geom::RingTorus::fixture(big + small, big, t0) }, (g.r(0.0, 6.0), PI + g.r(-0.4, 0.4)), small) }
            4 => { let a: f64 = g.r(0.05, 1.4); let v = big; let s = Surface::Cone(geom::Cone::at_apex(fr, geom::ConeSlope::fixture_half_angle(a))); let rho = (s.eval(0.0, v) - Point3::origin()).norm() * a.sin(); if rho < 20.0 * e { continue } ("cone", s, (g.r(0.0, 6.0), v), rho) }
            5 => { let q = g.r(0.2, 5.0); let (a, b) = (big, big * q); ("elliptic", Surface::EllipticCylinder { frame: fr, section: geom::SectionAxes::fixture(a, b, t0) }, (g.r(0.0, 6.0), 0.0), a.min(b).powi(2) / a.max(b)) }
            6 => { let q = g.r(0.3, 3.0); let (a, b) = (big, big * q); ("spheroid", Surface::Spheroid { frame: fr, radii: geom::SpheroidRadii::fixture(a, b, t0) }, (g.r(0.0, 6.0), g.r(-1.2, 1.2)), a.min(b).powi(2) / a.max(b)) }
            _ => ("plane", Surface::Plane { frame: fr }, (0.0, 0.0), 1e9),
        };
        let h = 1e-5; let su = (surf.eval(c.0 + h, c.1) - surf.eval(c.0 - h, c.1)).norm() / (2.0 * h);
        let hv = if matches!(name, "cylinder" | "elliptic" | "plane" | "cone") { big * 1e-3 } else { 1e-5 };
        let sv = (surf.eval(c.0, c.1 + hv) - surf.eval(c.0, c.1 - hv)).norm() / (2.0 * hv);
        let long = g.l(0.3, 2.5) * least.min(big); if long < 30.0 * e { continue }
        let th = if g.f() < 0.3 { FRAC_PI_2 * (g.f() * 4.0).floor() } else { g.r(0.0, 6.28) };
        let (ds, dc) = th.sin_cos(); let bend = if g.f() < 0.5 { 0.0 } else { g.r(-1.0, 1.0) };
        let path = |t: f64, off: f64| { let (x, y) = (long * t, bend * long * t * t * 0.5 + off); let (p, q) = (x * dc - y * ds, x * ds + y * dc); surf.eval(c.0 + p / su, c.1 + q / sv) };
        let hidden = std::env::var("HIDDEN").is_ok(); let k = if hidden { 6 } else { i % 6 };
        let Some((what, f)) = gap(k, &mut g, e, 0.4 * long) else { continue };
        let n = if hidden { 600 } else { 200 }; let fit = |off: &dyn Fn(f64) -> f64| Curve3::Nurbs(Arc::new(geom::NurbsCurve3::interpolate(&(0..=n).map(|k| { let t = k as f64 / n as f64; path(t, off(t)) }).collect::<Vec<_>>(), 3).unwrap()));
        let (a, b) = (fit(&|_| 0.0), fit(&*f));
        let whole = (0.0, 1.0); let (sa, sb) = (Span::new(&a, whole), Span::new(&b, whole));
        let (oa, ob) = (EdgeOnFace::new(&surf, (&a, whole), None), EdgeOnFace::new(&surf, (&b, whole), None));
        let ends = [(SpanEnd::Start, SpanEnd::Start)];
        let said = [apart_past_ends(&sa, &sb, &ends, Some([&oa, &ob]), band), apart_past_ends(&sb, &sa, &ends, Some([&ob, &oa]), band)];
        if (matches!(k, 3 | 4 | 6) && !said[0] && !said[1]) || (k < 3 && said[0] && said[1] && i % 60 > 5) { let t = tally.entry(format!("{name} {}", if big < 200.0 * e { "small" } else { "large" })).or_default(); t[0] += 1; if k < 3 { t[3] += 1 } else { t[1] += 1 } continue }
        // the truth: the signed way of b from a, at 1500 places of b
        let signed: Vec<f64> = (0..=900).map(|j| { let u = if hidden { j as f64 / 900.0 } else { (j as f64 / 900.0).powi(2) }; let p = b.eval(u); let near = |lo: f64, hi: f64| (0..=60).map(|m| lo + (hi - lo) * m as f64 / 60.0).map(|x| ((a.eval(x) - p).norm(), x)).min_by(|x, y| x.0.total_cmp(&y.0)).unwrap();
            let (mut lo, mut hi) = (0.0, 1.0); let mut best = (0.0, 0.0); for _ in 0..5 { best = near(lo, hi); let w = (hi - lo) / 30.0; lo = (best.1 - w).max(0.0); hi = (best.1 + w).min(1.0); }
            let mut x = best.1; for _ in 0..4 { let d = a.deriv(x); x = (x + (p - a.eval(x)).dot(d) / d.dot(d)).clamp(0.0, 1.0); } let best = ((a.eval(x) - p).norm(), x); let q = a.eval(x); let (d1, h) = (a.deriv(x), 1e-3 * long); let nrm = if matches!(name, "sphere" | "spheroid") { (q - Point3::origin()).cross(d1) } else { path(x, h) - path(x, -h) }; best.0 * (p - q).dot(nrm).signum() * if d1.norm() > 0.0 { 1.0 } else { 0.0 } }).collect();
        let (most, least_s) = (signed.iter().cloned().fold(0.0, f64::max), signed.iter().cloned().fold(0.0, f64::min));
        let crosses = most > 1.1 * e && least_s < -1.1 * e;
        let mut out = false; let mut back = false; for s in &signed { if s.abs() > 1.2 * e { out = true } if out && s.abs() < 0.9 * e { back = true } }
        let good = !back && signed.last().unwrap().abs() > 5.0 * e && (most < 0.05 * e || least_s > -0.05 * e);
        let t = tally.entry(format!("{name} {}", if big < 200.0 * e { "small" } else { "large" })).or_default();
        t[0] += 1;
        if crosses || back { t[1] += 1; if said[0] || said[1] { t[2] += 1; if std::env::var("TRACE").is_ok() { geom_brep::TRACE.store(true, std::sync::atomic::Ordering::Relaxed); println!("TRACE a, b"); let _ = apart_past_ends(&sa, &sb, &ends, Some([&oa, &ob]), band); geom_brep::TRACE.store(false, std::sync::atomic::Ordering::Relaxed); for (j, s) in signed.iter().enumerate() { if j % 9 == 0 && j < 500 { print!("{:.3}:{:.2} ", j as f64 / 900.0, s / e); } } println!(); } println!("WRONG {name} R/e {:.1} long/e {:.1} {what} most {:.2}e least {:.2}e back {back} said {said:?}", least / e, long / e, most / e, least_s / e); } }
        else if good { t[3] += 1; if !(said[0] && said[1]) { t[4] += 1; if t[4] < 12 { println!("LOSS {name} R/e {:.1} long/e {:.1} {what} most {:.2}e least {:.2}e said {said:?}", least / e, long / e, most / e, least_s / e); } } }
        else { t[5] += 1 }
    }
    println!("kind: pairs, bad, passed wrongly, good, not shown, neither"); for (k, v) in tally { println!("PAIRS {k}: {v:?}"); }
}
#[test]
fn q5_tiny_spline_fins() {
    let e = esc(); let body = lofted_cylinder(2.0, tol()); let solid = at_rest(&body, tol());
    let up = Vec3::unit_z(); let al = Vec3::new(0.8, 0.6, 0.0);
    let rod = at_rest(&revolved::<f64>(&[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 2.0, 0.0), (0.0, 2.0, 0.0)]), tol());
    for h in [100.0, 200.0, 400.0, 1000.0, 1e4, 1e5] { let h = h * e; if h > 0.3 { continue } for q in [1.05, 2.0, 5.0] { let r = q * h; let x = r - (r * r - h * h).sqrt(); if x < 5.0 * e { continue }
        for (n, wall, up, al, at) in [("spline", &solid, up, al, Point3::origin() + up * 1.0), ("rod", &rod, Vec3::unit_y(), ax().0, Point3::origin() + Vec3::unit_y() * 1.0)] {
            let Some(l) = fin(r, h, 0.1, 1.0, 0.0) else { println!("no fin"); continue };
            let Some(tool) = say("tool", std::panic::AssertUnwindSafe(|| at_rest(&extruded(sketch_from_axes(at, up.cross(al), up, tol()), vec![l], 4.0, tol()), tol()))) else { continue };
            for op in [BooleanOp::Subtract, BooleanOp::Intersect] { off(true); let was = cut(op, wall, &tool); off(false); let is = cut(op, wall, &tool);
                println!("{} tiny {n} h {:.0}e r {q}h {op:?}: was [{was:.120}] is [{is:.260}]", if was == is { "same" } else { "CHANGED" }, h / e); }
        } } }
}
/// two fins the floors excuse, and every other refusal after building, with the arm off
#[test]
fn q6_floors() {
    let w = |a: &[(f64, f64, f64)]| turned(a);
    let walls = [("rod", w(&[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 2.0, 0.0), (0.0, 2.0, 0.0)])), ("pipe", w(&[(0.55, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 2.0, 0.0), (0.55, 2.0, 0.0)])),
        ("cone", w(&[(0.75, 0.0, 0.0), (1.2, 0.0, 0.0), (0.9, 2.0, 0.0), (0.45, 2.0, 0.0)])), ("ball", w(&[(0.0, -0.2, 1.0), (0.0, 2.2, 0.0)]))];
    for (name, wall) in &walls { if !sel(name) { continue } let (mut a, mut b, mut n) = (0, 0, 0);
        for r in [0.3f64, 1.0, 3.0, 10.0, 30.0, 100.0] { for h in [0.05f64, 0.25, 0.9] { if h >= r || r - (r * r - h * h).sqrt() <= 5.0 * esc() { continue }
            for (x0, deg) in [(0.1, 37.0f64), (0.0, 90.0)] { let (s, c) = deg.to_radians().sin_cos(); let al = Vec3::new(c, 0.0, -s); let up = Vec3::unit_y();
                let Some(l) = fin(r, h, x0, 1.0, 0.8) else { println!("no fin {r} {h}"); continue };
                let tool = at_rest(&extruded(sketch_from_axes(Point3::origin(), up.cross(al), up, tol()), vec![l], 4.0, tol()), tol());
                for op in [BooleanOp::Subtract, BooleanOp::Intersect, BooleanOp::Union] { off(true); let was = cut(op, wall, &tool); off(false); let is = cut(op, wall, &tool); n += 1;
                    a += (was == "ok") as i32; b += (is == "ok") as i32;
                    if was != is { println!("CHANGED {name} r{r} h{h} x0 {x0} {op:?} was [{was:.200}] is [{is}]") } else if is.contains("ResultInvalid") { println!("invalid both {name} r{r} h{h} x0 {x0} {op:?}: {is:.260}") } else if is != "ok" { println!("unbuilt {name} r{r} h{h} x0 {x0} {op:?}: {is:.90}") } }
            } } }
        println!("FLOOR {name}: of {n} off {a} on {b}"); }
}

#[test]
fn q7_shallow() {
    let w = |a: &[(f64, f64, f64)]| turned(a); let up = Vec3::unit_y();
    let walls = [("rod", w(&[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 2.0, 0.0), (0.0, 2.0, 0.0)])),
        ("cone", w(&[(0.75, 0.0, 0.0), (1.2, 0.0, 0.0), (0.9, 2.0, 0.0), (0.45, 2.0, 0.0)])), ("ball", w(&[(0.0, -0.2, 1.0), (0.0, 2.2, 0.0)])), ("bigball", w(&[(0.0, -0.9, 1.0), (0.0, 2.9, 0.0)]))];
    for (name, wall) in &walls { if !sel(name) { continue }
        for r in [100.0f64, 200.0, 400.0, 1000.0, 3000.0, 1e4, 1e5] { for h in [0.4f64, 0.9, 1.3] { let x = r - (r * r - h * h).sqrt(); if x <= 5.0 * esc() { continue }
            for (x0, deg, foot) in [(0.1, 37.0f64, 0.4), (0.0, 90.0, 0.3), (0.3, 10.0, 0.5)] { let (s, c) = deg.to_radians().sin_cos(); let al = Vec3::new(c, 0.0, -s);
                let Some(l) = fin(r, h, x0, 1.0, foot) else { println!("no fin {r} {h}"); continue };
                let tool = at_rest(&extruded(sketch_from_axes(Point3::origin(), up.cross(al), up, tol()), vec![l], 4.0, tol()), tol());
                for op in [BooleanOp::Subtract, BooleanOp::Intersect] { let s0 = std::time::Instant::now(); off(true); let was = cut(op, wall, &tool); let t0 = s0.elapsed(); let s1 = std::time::Instant::now(); off(false); let is = cut(op, wall, &tool); let t1 = s1.elapsed();
                    println!("{} shallow {name} r{r} h{h} off {x:.1e} x0 {x0} {op:?} {t0:.1?} {t1:.1?} was [{was:.160}] is [{is}]", if was != is { "CHANGED" } else { "same" }); }
            } } } }
}

/// round walls: a cusp along the meridian or along the parallel, clean or crossed
#[test]
fn q9_round() {
    let e = esc(); let mut g = Rng(0xABCDEF1); let rounds: usize = std::env::var("N").ok().and_then(|n| n.parse().ok()).unwrap_or(120);
    for wall in round_walls::<f64>() {
        if !sel(wall.name) { continue }
        let (foot, top) = wall.room; let fr = wall.frame; let mut n = [0; 6];
        for i in 0..rounds {
            let rho = (fr.at(1e-6, foot) - fr.at(0.0, foot)).norm() / 1e-6; let per = (fr.at(0.0, foot + 1e-6) - fr.at(0.0, foot)).norm() / 1e-6;
            let along = g.f() < 0.5; let unit = if along { rho } else { per };
            let Some((what, f)) = gap(i % 6, &mut g, e, 0.3 * unit) else { continue };
            let f = |t: f64| f(t) / unit; let end = f(1.0); if end == 0.0 { continue }
            let mut b = wall.body.clone();
            let sides: [Box<dyn Fn(f64) -> Point3<f64>>; 3] = if along { let f = &f; [Box::new(move |t| fr.at(0.0, foot + (top - foot) * t)), Box::new(move |t| fr.at(-end * t * end.signum(), top)), Box::new(move |t| fr.at(-f(t) * end.signum(), foot + (top - foot) * t))] }
                else { let f = &f; [Box::new(move |t| fr.at(0.6 * t, foot)), Box::new(move |t| fr.at(0.6, foot + end.abs() * t)), Box::new(move |t| fr.at(0.6 * t, foot + f(t) * end.signum()))] };
            if let Err(x) = plant3(&mut b, wall.face, [&*sides[0], &*sides[1], &*sides[2]]) { n[5] += 1; if n[5] == 1 { println!("{} cannot plant {what}: {x:.200}", wall.name) } continue }
            let errs = found_on(&b, wall.face); let mine: Vec<_> = errs.iter().filter(|x| matches!(x, ValidationError::LoopCrossesItself { .. } | ValidationError::LoopSelfMeetingUndecided { .. })).collect();
            match i % 6 { 0..=2 => { n[0] += 1; if !errs.is_empty() { n[1] += 1; println!("LOST {} along {along} {what}: {:.300}", wall.name, format!("{errs:?}")); } }
                3 | 4 => { if mine.is_empty() { n[3] += 1; println!("MISSED {} along {along} {what}: all {:.300}", wall.name, format!("{:?}", topo::validate_geometric_structural(&b, tol()))); } else { n[2] += 1 } }
                _ => n[4] += mine.is_empty() as i32 }
        }
        println!("ROUND {}: good {} lost {}; bad caught {} missed {}; shallow passed {}; not planted {}", wall.name, n[0], n[1], n[2], n[3], n[4], n[5]);
    }
}
fn charts() -> Vec<(String, Surface<f64>, (f64, f64), (f64, f64))> {
    let mut v = Vec::new(); let t = tol();
    for (name, body) in lofts() { let mut k = 0; for (face, _) in body.faces() { let s = body.face_surface(face).unwrap(); if s.spline_chart().is_none() { continue } k += 1; if k > 2 { continue }
        if let Some((c, w)) = patch(&body, face) {
            v.push((name.to_string(), s.clone(), c, w));
            if k == 1 { if let Surface::Nurbs(n) = s { for d in [0.05, -0.05] { match geom_brep::approx_offset_surface(n.clone(), d, t) { Ok(o) => v.push((format!("{name} offset {d}"), Surface::Approx(o.surface().clone()), c, w)), Err(x) => println!("no offset {name} {d} {x:.150}") } } } }
        } else { println!("no patch {name}") } } }
    for (what, half, climb) in [("bar", 2.0e-3, 10.0e-3), ("fine", 2.0e-3, 0.5e-3), ("big", 1.0, 3.0)] {
        let lp = profile::test_support::bulge_loop([(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].iter().map(|&(x, y)| (Point2::new(x * half, y * half), 0.0)).collect());
        let pr = profile::Profile::new(sweep::test_support::sketch_at(0.0), vec![lp]).validate(t).unwrap();
        match sweep::screw_sweep(sweep::ScrewSection::Across { profile: &pr, at: Point2::new(0.0, 0.0) }, climb, sweep::ScrewExtent::Turns(0.8), t) { Err(x) => println!("no screw {what} {x:.200}"), Ok(b) => { let body = b.body.into_body();
            for (face, _) in body.faces() { let s = body.face_surface(face).unwrap(); if s.spline_chart().is_none() { continue } if let Some((c, w)) = patch(&body, face) { v.push((format!("screw {what}"), s.clone(), c, w)); break } } } }
    }
    v
}
/// pairs on spline charts, with their images
#[test]
fn q8_spline_pairs() {
    let band = Band::linear(tol()).unwrap(); let e = band.escalate(); let mut g = Rng(0x7777_1234_5678);
    let rounds: usize = std::env::var("N").ok().and_then(|n| n.parse().ok()).unwrap_or(200);
    for (name, surf, c, w) in charts() {
        if !sel(&name) { continue }
        let mut n = [0; 6]; let (du, dv) = tangents(&surf, c); let (un, vn) = (du.norm(), dv.norm());
        let size = (un * w.0).min(vn * w.1); let mut why = 0;
        for i in 0..rounds {
            // Gram-Schmidt in the chart: a unit way and one square to it
            let th = g.r(0.0, 6.28); let (sn, cs) = th.sin_cos(); let e1 = du / un; let raw = dv - e1 * dv.dot(e1); let h = raw.norm();
            // a surface vector x e1 + y e2 is chart ( x/un - y (dv.e1)/(un h), y/h )
            let uv = |x: f64, y: f64| (x / un - y * dv.dot(e1) / (un * h), y / h);
            let long = size * g.l(0.05, 0.3); if long < 30.0 * e { continue }
            let Some((what, f)) = gap(i % 6, &mut g, e, 0.3 * long) else { continue };
            let image = |t: f64, o: f64| { let (x, y) = (long * (t - 0.3), o); let q = uv(x * cs - y * sn, x * sn + y * cs); Point2::new(c.0 + q.0, c.1 + q.1) };
            let m = 200; let ts: Vec<f64> = (0..=m).map(|k| k as f64 / m as f64).collect();
            let made = |off: &dyn Fn(f64) -> f64| { let im: Vec<_> = ts.iter().map(|&t| image(t, off(t))).collect(); let sp: Vec<_> = im.iter().map(|q| surf.eval(q.x, q.y)).collect();
                (Curve3::Nurbs(Arc::new(geom::NurbsCurve3::interpolate_with_params(&sp, 3, &ts).unwrap())), geom_brep::Pcurve::General(Arc::new(geom::NurbsCurve2::interpolate_with_params(&im, 3, &ts).unwrap()))) };
            let (a, b) = (made(&|_| 0.0), made(&*f)); let z = (0.0, 1.0);
            let (sa, sb) = (Span::new(&a.0, z), Span::new(&b.0, z)); let (oa, ob) = (EdgeOnFace::new(&surf, (&a.0, z), Some(&a.1)), EdgeOnFace::new(&surf, (&b.0, z), Some(&b.1)));
            let ends = [(SpanEnd::Start, SpanEnd::Start)];
            let said = [apart_past_ends(&sa, &sb, &ends, Some([&oa, &ob]), band), apart_past_ends(&sb, &sa, &ends, Some([&ob, &oa]), band)];
            match i % 6 { 0..=2 => { n[0] += 1; if !(said[0] && said[1]) { n[1] += 1; why += 1; if why < 6 { println!("LOSS {name} long/e {:.1} {what} {said:?}", long / e) } } }
                3 | 4 => { n[2] += 1; if said[0] || said[1] { n[3] += 1; println!("WRONG {name} long/e {:.1} {what} {said:?}", long / e) } } _ => {} }
        }
        println!("SPLINE {name} (size {size:.2e}): good {} not shown {}; bad {} passed {}", n[0], n[1], n[2], n[3]);
    }
}

#[test]
fn q10_tiny() {
    let e = esc(); let w = |a: &[(f64, f64, f64)]| turned(a); let up = Vec3::unit_y();
    let walls = [("rod", w(&[(0.0, -1.0, 0.0), (1.0, -1.0, 0.0), (1.0, 1.0, 0.0), (0.0, 1.0, 0.0)])), ("cone", w(&[(1.2, -1.0, 0.0), (0.4, 1.0, 0.0), (0.0, 1.0, 0.0), (0.0, -1.0, 0.0)])), ("ball", w(&[(0.0, -1.2, 1.0), (0.0, 1.2, 0.0)]))];
    let mut tally: std::collections::BTreeMap<String, [i32; 3]> = Default::default();
    for (name, wall) in &walls { if !sel(name) { continue }
        for hh in [50.0, 100.0, 150.0, 200.0, 300.0, 500.0, 1000.0, 3000.0, 10000.0] { for q in [1.01, 1.05, 1.1, 1.25, 1.5, 2.0] { let h = hh * e; if h > 0.3 { continue } let r = q * h; let x = r - (r * r - h * h).sqrt(); if x < 8.0 * e { continue }
            for (x0, deg) in [(0.1, 37.0f64), (0.0, 90.0), (0.4, 10.0), (-0.3, 60.0)] { let (s, c) = deg.to_radians().sin_cos(); let al = Vec3::new(c, 0.0, -s);
                let Some(l) = fin(r, h, x0, 1.0, 0.05) else { println!("no fin {r} {h}"); continue };
                let Some(tool) = say("tool", std::panic::AssertUnwindSafe(|| at_rest(&extruded(sketch_from_axes(Point3::origin(), up.cross(al), up, tol()), vec![l], 4.0, tol()), tol()))) else { continue };
                for op in [BooleanOp::Subtract, BooleanOp::Intersect, BooleanOp::Union] { off(true); let was = cut(op, wall, &tool); off(false); let is = cut(op, wall, &tool);
                    let t = tally.entry(format!("{name} r/h {q} h/e {hh:>6}")).or_default(); t[0] += 1; t[1] += (was == "ok") as i32; t[2] += (is == "ok") as i32;
                    if was != is { println!("CHANGED {name} h {hh}e r {q}h x0 {x0} {op:?}: was [{was:.100}] is [{is}]"); } }
            } } } }
    for (k, v) in tally { println!("TINY {k}: of {} off {} on {}", v[0], v[1], v[2]); }
}

/// the crescent between two circles of radii `r` and `q r` that touch, its own axis `up`
fn crescent(r: f64, q: f64) -> Option<ProfileLoop<f64>> { let t = tol();
    let l = start(Point2::new(0.0, 2.0 * r * q)).angle(-FRAC_PI_2, t).ok()?.line(2.0 * r * (q - 1.0), t).ok()?.turn(FRAC_PI_2, t).ok()?.arc_to(End { p: Point2::new(0.0, 0.0) }, t).ok()?.cusp().arc_to(End { p: Start }, t).ok()?; Some(l.into()) }
#[test]
fn q11_cut() {
    let up = Vec3::unit_y(); let w = |a: &[(f64, f64, f64)]| turned(a);
    let walls = [("rod", w(&[(0.0, -1.0, 0.0), (1.0, -1.0, 0.0), (1.0, 1.0, 0.0), (0.0, 1.0, 0.0)])), ("ball", w(&[(0.0, -1.2, 1.0), (0.0, 1.2, 0.0)]))];
    let run = |name: &str, wall: &Solid, tool: &Solid, what: String| for op in [BooleanOp::Subtract, BooleanOp::Intersect] { off(true); let was = cut(op, wall, tool); off(false); let is = cut(op, wall, tool); println!("{} {name} {what} {op:?}: was [{was:.70}] is [{is}]", if was != is { "CHANGED" } else { "same" }); };
    for (name, wall) in &walls { if !sel(name) { continue }
        for r in [0.3, 0.1, 0.03, 0.01, 0.003] { for q in [2.0, 1.3, 1.1, 1.05, 1.02, 1.01] { for turn in [0.0, 1.5707] {
            let Some(l) = crescent(r, q) else { println!("no crescent {r} {q}"); continue };
            let al = ax().0; let across = up.cross(al); let (u, v) = if turn > 0.0 { (up, across * -1.0) } else { (across, up) };
            let Some(tool) = say("tool", std::panic::AssertUnwindSafe(|| at_rest(&extruded(sketch_from_axes(Point3::origin(), u, v, tol()), vec![l], 4.0, tol()), tol()))) else { continue };
            run(name, wall, &tool, format!("crescent r {r} by {q} turned {turn}")); } } }
        // fins wrapped round the wall: the straight side square to the axis
        for r in [3.0f64, 30.0, 100.0, 300.0, 1000.0, 3000.0] { for h in [0.5f64, 0.8, 0.9, 1.7] { let x = r - (r * r - h * h).sqrt(); if x < 8.0 * esc() { continue }
            let foot = if h > 1.0 { -0.85 } else { 0.05 };
            let Some(l) = fin(r, h, 0.1, 1.0, foot) else { println!("no fin {r} {h}"); continue }; let al = ax().0; let across = up.cross(al);
            for sg in [1.0, -1.0] { let v = across * sg; let u = v.cross(al);
                let Some(tool) = say("tool", std::panic::AssertUnwindSafe(|| at_rest(&extruded(sketch_from_axes(Point3::origin(), u, v, tol()), vec![l.clone()], 4.0, tol()), tol()))) else { continue };
                run(name, wall, &tool, format!("wrapped fin r {r} h {h} way {sg}")); } } }
    }
}

/// the part cuts of the spline edges of a body, as shares of their runs
fn cuts(b: &Solid) -> Vec<Vec<f64>> { let band = Band::linear(tol()).unwrap(); let b: &Body<f64> = b; let mut out = Vec::new();
    for (_, e) in b.edges() { let Some(c) = b.get_curve_geom(e.curve).and_then(|c| c.certified()) else { continue }; if !matches!(c.carrier(), Curve3::Nurbs(_)) { continue } let (l, h) = c.params();
        out.push(geom_brep::curve_pair::parts_that_run_on(&Span::new(c.carrier(), c.params()), band).map(|p| p[1..].iter().map(|q| (q.0 - l) / (h - l)).collect()).unwrap_or_else(|_| vec![-1.0])); } out }
#[test]
fn q12_tuned() {
    let up = Vec3::unit_y(); let wall = turned(&[(0.0, -1.0, 0.0), (1.0, -1.0, 0.0), (1.0, 1.0, 0.0), (0.0, 1.0, 0.0)]); let al = ax().0;
    for r in [0.3f64, 0.1, 0.01] { if r < 300.0 * esc() { continue }
        let tool = |th: f64| fin(r, r * th.sin(), 0.1, 1.0, 0.05).map(|l| at_rest(&extruded(sketch_from_axes(Point3::origin(), up.cross(al), up, tol()), vec![l], 4.0, tol()), tol()));
        let made = |op, th: f64| -> Option<Solid> { off(true); let t = tool(th)?; match topo::boolean_op_with(op, &wall, &t, topo::SweepStrategy::Realized, tol()) { Ok(BooleanResult::Body(b)) => Some(b.body), _ => None } };
        for op in [BooleanOp::Subtract, BooleanOp::Intersect] {
            let n = |th: f64| made(op, th).map(|b| { let c = cuts(&b); (c.iter().map(|c| c.len()).max().unwrap_or(0), c) });
            let mut last: Option<(f64, usize)> = None;
            for k in 0..45 { let th = 0.5 + 0.022 * f64::from(k); let Some((c, _)) = n(th) else { println!("r {r} {op:?} turn {th:.3}: no body"); continue };
                if let Some((lo, was)) = last && was != c { let (mut lo, mut hi) = (lo, th); while hi - lo > 1e-9 { let m = 0.5 * (lo + hi); match n(m) { Some((c, _)) if c == was => lo = m, Some(_) => hi = m, None => break } }
                    println!("r {r} {op:?}: parts {} to {} at a turn of {hi:.9} rad", was + 1, c + 1);
                    for d in [-1e-3, -1e-5, 1e-8, 1e-6, 1e-5, 1e-4, 3e-4, 1e-3, 3e-3, 1e-2, 3e-2, 6e-2] { let th = hi + d; let Some(t) = tool(th) else { continue }; off(true); let was = cut(op, &wall, &t); let cs = n(th).map(|n| n.1); off(false); let is = cut(op, &wall, &t);
                        println!("{} tuned r {r} h {} {op:?} past by {d:e}: cuts {cs:?} was [{was:.60}] is [{is:.330}]", if was != is { "CHANGED" } else { "same" }, r * th.sin()); } }
                last = Some((th, c)); }
        } }
}

#[test]
fn q13_missed() {
    let e = 1e-8;
    for wall in round_walls::<f64>() { if !sel(wall.name) { continue } let (foot, top) = wall.room; let fr = wall.frame; let (mut n, mut miss) = (0, 0);
        let unit = (fr.at(1e-6, foot) - fr.at(0.0, foot)).norm() / 1e-6;
        for s in [0.7670109693484907f64, 0.3, 0.5, 0.7, 0.9] { for d in [2102.93f64, 20.0, 200.0, 1000.0, 5000.0, 20000.0, 100000.0] { for flip in [1.0, -1.0] {
            let a = d * e * 6.75 / s.powi(3); let f = move |t: f64| a * t * t * (t - s) / unit; let end = f(1.0);
            let mut b = wall.body.clone(); let sides: [Box<dyn Fn(f64) -> Point3<f64>>; 3] = [Box::new(move |t| fr.at(0.0, foot + (top - foot) * t)), Box::new(move |t| fr.at(-flip * end * t, top)), Box::new(move |t| fr.at(-flip * f(t), foot + (top - foot) * t))];
            if let Err(x) = plant3(&mut b, wall.face, [&*sides[0], &*sides[1], &*sides[2]]) { println!("no plant {} s {s} d {d} {x:.120}", wall.name); continue }
            n += 1; let errs = topo::validate_geometric_structural(&b, tol()).err().unwrap_or_default();
            if !errs.iter().any(|x| matches!(x, ValidationError::LoopCrossesItself { .. } | ValidationError::LoopSelfMeetingUndecided { .. })) { miss += 1; println!("MISSED {} s {s} d {d} flip {flip}: {:.700}", wall.name, format!("{errs:?}")); }
        } } }
        println!("MISS {}: of {n} missed {miss}", wall.name); }
}
}
