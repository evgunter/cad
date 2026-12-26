// Review probe: native bodies, exported at several stated uncertainties and read back, on both trees.
#![allow(clippy::all, clippy::pedantic, dead_code)]
use super::edge_draw::Rng;
use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{PathLeg, Revolution, RevolveAxis, path_sweep, revolve};
use topo::AtRestBody;
type Pts = Vec<(Point2<f64>, f64)>;
fn turn(c: f64, angle: f64) -> PathLeg<f64> { PathLeg::Turn { axis: RevolveAxis { origin: Point2::new(c, 0.0), dir: Vec2::new(0.0, c.signum()) }, angle } }
fn about(pts: Pts, how: Revolution<f64>, upright: bool, tol: Tol) -> Result<AtRestBody<f64>, String> {
    let plane = if upright { SketchPlane::from_frame(RigidMotion::rotation(UnitVec3::exact_x(), core::f64::consts::FRAC_PI_2).unwrap()) } else { SketchPlane::xy() };
    let p = Profile::new(plane, vec![bulge_loop(pts)]).validate(tol).map_err(|e| format!("profile {e:?}"))?;
    revolve(&p, RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) }, how, tol).map(|b| b.body).map_err(|e| format!("revolve {e:?}"))
}
fn swept(section: Pts, legs: &[PathLeg<f64>], tol: Tol) -> Result<AtRestBody<f64>, String> {
    let p = Profile::new(SketchPlane::xy(), vec![bulge_loop(section)]).validate(tol).map_err(|e| format!("profile {e:?}"))?;
    path_sweep(&p, legs, tol).map(|b| b.body).map_err(|e| format!("sweep {e:?}"))
}
/// A closed polygon with some corners filleted tangent.
fn filleted(corners: &[(f64, f64)], g: &mut Rng, p_fillet: f64, keep: impl Fn(usize) -> bool) -> Pts {
    let n = corners.len(); let mut out = Vec::new();
    for i in 0..n {
        let (a, b, c) = (corners[(i + n - 1) % n], corners[i], corners[(i + 1) % n]);
        let (b2, u, w) = (Point2::new(b.0, b.1), Vec2::new(a.0 - b.0, a.1 - b.1), Vec2::new(c.0 - b.0, c.1 - b.1));
        let (lu, lw) = (u.norm(), w.norm()); let (u, w) = (u * (1.0 / lu), w * (1.0 / lw));
        let inner = u.dot(w).clamp(-1.0, 1.0).acos(); let turn = core::f64::consts::PI - inner;
        let cross = -u.x * w.y + u.y * w.x; // sign of the turn from (a→b) to (b→c)
        if keep(i) || g.u() > p_fillet || turn < 0.05 { out.push((b2, 0.0)); continue }
        let cut = g.r(0.1, if g.u() < 0.3 { 0.4999 } else { 0.4 }) * lu.min(lw);
        out.push((b2 + u * cut, (turn / 4.0).tan() * if cross > 0.0 { 1.0 } else { -1.0 }));
        out.push((b2 + w * cut, 0.0));
    }
    out
}
fn meridian(g: &mut Rng) -> Pts {
    // up the outside, down the inside: cylinders, cones, planes, with tangent fillets between
    let n = 2 + g.k(4); let mut c = Vec::new(); let base = if g.u() < 0.3 { 0.0 } else { g.r(0.2, 1.0) };
    c.push((base, 0.0));
    let mut h = 0.0; let mut r = base + g.r(0.3, 1.0);
    c.push((r, 0.0));
    for _ in 0..n { match g.k(3) { 0 => { h += g.r(0.2, 0.8); } 1 => { h += g.r(0.2, 0.8); r = (r + g.r(-0.5, 0.5)).max(base + 0.15); } _ => { let to = (r + g.r(-0.5, 0.5)).max(base + 0.15); if (to - r).abs() < 0.05 { h += 0.3 } else { r = to } } } if c.last() != Some(&(r, h)) { c.push((r, h)); } }
    h += 0.3; c.push((r, h)); c.push((base, h));
    let m = c.len(); let axis = base == 0.0;
    filleted(&c, g, 0.7, move |i| axis && (i == 0 || i == m - 1))
}
fn circle(r: f64, s: f64) -> Pts { [s, s + core::f64::consts::PI].map(|a| (Point2::new(r * a.cos(), r * a.sin()), 1.0)).to_vec() }
fn legs(g: &mut Rng, reach: f64) -> Vec<PathLeg<f64>> {
    let n = 2 + g.k(3); let mut last = 0.0f64; let mut out = Vec::new();
    for _ in 0..n {
        if g.u() < 0.35 { out.push(PathLeg::Line { length: g.r(0.05, 1.0) }); continue }
        let mut ring = reach * g.r(1.2, 8.0) * g.sign();
        if last != 0.0 && g.u() < 0.3 { ring = last * (1.0 + 10f64.powf(g.r(-9.0, -2.0))) }
        last = ring; out.push(turn(ring, g.r(0.1, 1.5)));
    }
    out
}
pub fn body(i: u64, tol: Tol) -> (&'static str, Result<AtRestBody<f64>, String>) {
    let mut g = Rng(i.wrapping_mul(0xA24B_AED4_963E_E407) ^ 0x77);
    let unite = |a: Result<AtRestBody<f64>, String>, b: Result<AtRestBody<f64>, String>| -> Result<AtRestBody<f64>, String> {
        match topo::union(&a?, &b?, tol) { Ok(topo::BooleanResult::Body(b)) => Ok(topo::test_support::finished("u", b.body.into_body(), tol)), Ok(_) => Err("union: no body".into()), Err(e) => Err(format!("union {e:?}")) }
    };
    match i % 6 {
        0 => ("pipe", { let r = g.r(0.05, 0.5); let l = legs(&mut g, r); swept(circle(r, g.r(0.0, 6.0)), &l, tol) }),
        1 => ("bar", { let n = 3 + g.k(5); let t = g.r(0.0, 6.0); let r = g.r(0.1, 0.4);
            let c: Vec<_> = (0..n).map(|k| { let a = t + 6.283185307 * k as f64 / n as f64; (r * a.cos(), r * a.sin()) }).collect();
            let s = filleted(&c, &mut g, 0.4, |_| false); let l = legs(&mut g, r); swept(s, &l, tol) }),
        2 | 3 => ("turned", { let m = meridian(&mut g); about(m, Revolution::Full, false, tol) }),
        4 => ("turned part way", { let m = meridian(&mut g); let a = g.r(0.3, 5.5); about(m, Revolution::Partial(a), false, tol) }),
        _ => { let r = g.r(0.1, 0.4); let ring = r * g.r(1.4, 6.0); let bend = swept(circle(r, g.r(0.0, 6.0)), &[turn(ring, g.r(0.3, 1.2))], tol);
            match g.k(3) {
                0 => ("ball on a bend", { let back = g.r(0.0, 0.6) * r; let big = r.hypot(back);
                    let c = -back; unite(bend, about(vec![(Point2::new(0.0, c - big), 1f64.min((core::f64::consts::PI / 4.0).tan())), (Point2::new(0.0, c + big), 0.0)], Revolution::Full, true, tol)) }),
                1 => ("flare on a bend", { let f = g.r(0.3, 1.5) * r;
                    unite(bend, about(vec![(Point2::new(0.0, -f), 0.0), (Point2::new(r + f, -f), -(core::f64::consts::PI / 8.0).tan()), (Point2::new(r, 0.0), 0.0), (Point2::new(0.0, 0.0), 0.0)], Revolution::Full, true, tol)) }),
                _ => ("taper on a bend", { let w = r * g.r(0.3, 2.5); let l = g.r(0.2, 1.0);
                    unite(bend, about(vec![(Point2::new(0.0, -l), 0.0), (Point2::new(w, -l), 0.0), (Point2::new(r, 0.0), 0.0), (Point2::new(0.0, 0.0), 0.0)], Revolution::Full, true, tol)) }),
            } }
    }
}
fn vol(b: &AtRestBody<f64>, tol: Tol) -> f64 { b.measure(topo::test_support::pinned_resolution::<f64>(tol)).map(|m| m.enclosure.volume).unwrap_or(f64::NAN) }
#[test]
fn bodies() {
    let get = |k: &str, d: u64| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let tol = Tol::witness(); let (from, n) = (get("PROBE_FROM", 0), get("PROBE_N", 200));
    std::panic::set_hook(Box::new(|_| {}));
    let next = std::sync::atomic::AtomicU64::new(from); let lines = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| for _ in 0..4 { s.spawn(|| loop {
        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if i >= from + n { break }
        let got = std::panic::catch_unwind(|| body(i, tol));
        let (name, b) = match got { Ok((n, Ok(b))) => (n, b), Ok((n, Err(e))) => { lines.lock().unwrap().push((i, format!("{i}\t{n}\tNATIVE\t{}", e.chars().take(90).collect::<String>()))); continue } Err(_) => { lines.lock().unwrap().push((i, format!("{i}\t?\tNATIVE\tpanic"))); continue } };
        let want = vol(&b, tol);
        for w in [1.0, 100.0, 1e4] {
            let o = step_export::StepOptions { uncertainty_m: Some(w * tol.eps()), ..Default::default() };
            let line = match step_export::step_string(&b, &o, tol) {
                Err(e) => format!("EXPORT {e:?}").chars().take(120).collect(),
                Ok(text) => match std::panic::catch_unwind(|| crate::import_step(&text, &crate::ImportOptions::default(), tol)) {
                    Err(_) => "PANIC".into(),
                    Ok(Err(e)) => format!("ERR\t{}", e.render().replace(['\n', '\t'], " ")),
                    Ok(Ok(crate::StepImport::Solid { body, .. })) => { let v = vol(&body, tol); let far = (v - want).abs() / want; format!("OK\t{}\t{:.12}\tfaces {} edges {}", if far < 1e-9_f64.max(w * tol.eps() * 1e3) { "same" } else { "VOLUME MOVED" }, v, body.faces().count(), body.edges().count()) }
                    Ok(Ok(_)) => "OK other".into(),
                },
            };
            lines.lock().unwrap().push((i, format!("{i}\t{name}\t{w:e}\t{line}")));
        }
    }); });
    let mut l = lines.into_inner().unwrap(); l.sort();
    std::fs::write(std::env::var("PROBE_OUT").unwrap(), l.into_iter().map(|x| x.1 + "\n").collect::<String>()).unwrap();
}
