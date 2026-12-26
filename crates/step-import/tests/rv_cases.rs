use super::*;
/// The zoo: name, body, half-angle(s) for tilts, reference radius.
pub fn zoo() -> Vec<(String, Result<(Body<f64>, S), String>, f64)> {
    let f = |r0: f64, r1: f64| rev(&[(r0, 0.0), (r1, 1.0)]);
    let a = 0.5f64.atan();
    let w = || f(0.5, 1.0);
    let mut z: Vec<(String, Result<(Body<f64>, S), String>, f64)> = vec![
        ("wide".into(), Ok(w()), a), ("narrow".into(), Ok(f(1.0, 0.5)), a),
        ("whole".into(), Ok(rev(&[(1.0, 0.0), (0.0, 1.0)])), 1f64.atan()),
        ("needle".into(), Ok(rev(&[(0.05, 0.0), (0.0, 1.0)])), 0.05f64.atan()),
        ("needle-frustum".into(), Ok(f(0.02, 0.04)), 0.02f64.atan()),
        ("flat".into(), Ok(rev(&[(1.0, 0.0), (0.0, 0.05)])), 20f64.atan()),
        ("flat-frustum".into(), Ok(rev(&[(1.0, 0.0), (0.4, 0.03)])), 20f64.atan()),
        ("hourglass".into(), Ok(rev(&[(1.0, 0.0), (0.2, 0.8), (0.2, 1.2), (1.0, 2.0)])), 1f64.atan()),
        ("waist".into(), Ok(rev(&[(1.0, 0.0), (0.2, 0.8), (1.0, 1.6)])), 1f64.atan()),
        ("spindle".into(), Ok(rev(&[(0.0, 0.0), (0.8, 0.8), (0.0, 1.6)])), 1f64.atan()),
        ("wedge100".into(), Ok(rev_by(&[(0.5, 0.0), (1.0, 1.0)], Some(1.8))), a),
        ("wedge60-apex".into(), Ok(rev_by(&[(1.0, 0.0), (0.0, 1.0)], Some(1.0))), 1f64.atan()),
    ];
    if want("wide-zhole") { z.push(("wide-zhole".into(), op('-', w(), cylz(0.2, 0.5, 0.12, (-3.0, 3.0))), a)); }
    if want("wide-zhole-on-arc") { z.push(("wide-zhole-on-arc".into(), op('-', w(), cylz(0.45, 0.6, 0.1, (-3.0, 3.0))), a)); }
    if want("wide-2zholes") { z.push(("wide-2zholes".into(), op('-', w(), cylz(0.45, 0.3, 0.08, (0.0, 3.0))).and_then(|b| op('-', b, cylz(0.45, 0.7, 0.08, (0.0, 3.0)))), a)); }
    if want("wide-ybore") { z.push(("wide-ybore".into(), op('-', w(), rev(&[(0.25, -1.0), (0.25, 2.0)])), a)); }
    if want("wide-conebore") { z.push(("wide-conebore".into(), op('-', w(), rev(&[(0.35, -0.5), (0.05, 1.5)])), a)); }
    let pocket = |y0: f64, y1: f64, out: f64| bx([(-3.0, 3.0), (y0, y1), (out, 3.0)]);
    if want("wide-slot") { z.push(("wide-slot".into(), op('-', w(), pocket(0.4, 0.5, 0.1)), a)); }
    if want("wide-2slots") { z.push(("wide-2slots".into(), op('-', w(), pocket(0.25, 0.35, 0.1)).and_then(|b| op('-', b, pocket(0.6, 0.7, 0.15))), a)); }
    if want("wide-3slots") { z.push(("wide-3slots".into(), op('-', w(), pocket(0.2, 0.3, 0.1)).and_then(|b| op('-', b, pocket(0.45, 0.55, 0.15))).and_then(|b| op('-', b, pocket(0.7, 0.8, 0.2))), a)); }
    if want("wide-3slots-both") { z.push(("wide-3slots-both".into(), op('-', w(), pocket(0.2, 0.3, 0.1)).and_then(|b| op('-', b, pocket(0.45, 0.55, 0.15))).and_then(|b| op('-', b, bx([(-3.0, 3.0), (0.6, 0.7), (-3.0, -0.2)]))), a)); }
    if want("wide-tiltslot") { z.push(("wide-tiltslot".into(), op('-', w(), { let m = Affine3::rotation_about_axis(Point3::new(0.4, 0.5, 0.0), Vec3::unit_z(), 0.4); let (b, _) = pocket(0.4, 0.55, 0.2);
        let (c, s) = (0.4f64.cos(), 0.4f64.sin()); // local y = -s (x-.4) + c (y-.5) + .5
        let k = |y: f64| y - 0.5 + (-s * 0.4 + c * 0.5);
        (mv(&b, &m), S::Half([0., 0., -1.], -0.2).and(S::Half([-s, c, 0.], k(0.55))).and(S::Half([s, -c, 0.], -k(0.4)))) }), a)); }
    if want("wide-bar") { z.push(("wide-bar".into(), op('+', w(), bx([(0.2, 0.5), (0.4, 0.6), (-1.5, 1.5)])), a)); }
    if want("wide-xbar") { z.push(("wide-xbar".into(), op('+', w(), bx([(-1.5, 1.5), (0.4, 0.6), (-0.2, 0.2)])), a)); }
    if want("wide-zpeg") { z.push(("wide-zpeg".into(), op('+', w(), cylz(0.4, 0.5, 0.1, (-1.5, 1.5))), a)); }
    if want("wide-ball") { z.push(("wide-ball".into(), op('+', w(), ball([0.4, 0.5, 0.6], 0.2)), a)); }
    if want("wide-dimple") { z.push(("wide-dimple".into(), op('-', w(), ball([0.4, 0.5, 0.65], 0.2)), a)); }
    if want("cone+cone") { z.push(("cone+cone".into(), op('+', rev(&[(1.0, 0.0), (0.0, 1.0)]), rev(&[(0.2, -0.5), (0.7, 1.5)])), 1f64.atan())); }
    if want("cone+box") { z.push(("cone+box".into(), op('+', rev(&[(1.0, 0.0), (0.0, 1.0)]), bx([(0.1, 1.2), (-0.2, 0.3), (0.1, 1.2)])), 1f64.atan())); }
    if want("cone-in-box") { z.push(("cone-in-box".into(), op('*', rev(&[(1.0, 0.0), (0.0, 1.0)]), bx([(-0.4, 2.0), (-0.1, 2.0), (-0.3, 0.5)])), 1f64.atan())); }
    z
}
fn want(n: &str) -> bool { std::env::var("RV_EXACT").map_or(true, |e| e == n) }
fn env(k: &str, d: usize) -> usize { std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d) }
fn only() -> String { std::env::var("RV_ONLY").unwrap_or_default() }

/// Claims 1, 8: each zoo body at steep and parallel planes.
#[test]
fn zoo_open() {
    let (si, so, mvd) = (env("RV_IN", 0) == 1, env("RV_OUT", 0) == 1, env("RV_MOVE", 0) == 1);
    let o = Opt { step_in: si, step_out: so, pose: mvd.then(askew), pts: env("RV_PTS", 30) };
    for (name, b, a) in zoo() {
        if !name.contains(&only()) || std::env::var("RV_EXACT").is_ok_and(|e| e != name) { continue; }
        let b = match b { Ok(b) => b, Err(e) => { say(&name, &format!("BUILD {e}")); continue; } };
        let e = [("body")].map(|w| sound(w, &fin(b.0.clone()), &b.1, &Affine3::identity(), &[], None));
        if !e[0].is_empty() { say(&name, &format!("ORACLE {:?}", e)); }
        let (sa, ca) = (a.sin(), a.cos());
        let rr = match name.as_str() { n if n.starts_with("needle-f") => 0.025, n if n.starts_with("needle") => 0.03, _ => 0.45 };
        let y = if name.starts_with("flat") { 0.012 } else if name.starts_with("hour") { 0.4 } else { 0.5 };
        // normals (tilt from axis-parallel): beta = angle of plane to the axis, open where beta <= a
        let mut planes = vec![];
        for (k, x) in [0.1, 0.45, 0.9, 1.35].into_iter().enumerate() { planes.push((format!("par{k}"), [1.0, 0.0, 0.0], [x * rr, y, 0.0])); }
        planes.push(("parz".into(), [0.0, 0.0, 1.0], [0.0, y, 0.7 * rr]));
        planes.push(("parxz".into(), [0.6, 0.0, 0.8], [0.0, y, 0.6 * rr]));
        for s in [1.0, -1.0] { for t in [0.0, 0.6 * rr] {
            planes.push((format!("parab{s}@{t:.2}"), [ca, s * sa, 0.0], [t, y, 0.0]));
            planes.push((format!("parabxz{s}@{t:.2}"), [0.6 * ca, s * sa, 0.8 * ca], [0.0, y, t]));
            let h = a * 0.6; planes.push((format!("hyp{s}@{t:.2}"), [h.cos(), s * h.sin(), 0.0], [t, y, 0.0]));
            planes.push((format!("hypz{s}@{t:.2}"), [0.0, s * h.sin(), h.cos()], [0.0, y, t]));
        } }
        for (pn, n, at) in planes { let t = std::time::Instant::now(); let (r, _) = judge(&b, n, at, o); say(&format!("{name}/{pn} ({:.1}s)", t.elapsed().as_secs_f64()), &r); }
    }
}
/// Claim 10: a random survey over every tilt, for main against head.
#[test]
fn survey() {
    let seed = env("RV_SEED", 1) as u64; let n = env("RV_N", 8);
    for (name, b, a) in zoo() {
        if !name.contains(&only()) || std::env::var("RV_EXACT").is_ok_and(|e| e != name) { continue; }
        let Ok(b) = b else { continue };
        let mut g = Rng(seed ^ name.bytes().fold(7u64, |h, c| h.wrapping_mul(131).wrapping_add(c as u64)));
        let scale = if name.starts_with("needle") { 0.03 } else { 0.8 };
        let mut ys = vec![]; b.1.ys(&mut ys); let top = if name.starts_with("flat") { 0.04 } else { 1.0 };
        for i in 0..n {
            let th = g.r(0.0, 6.283); let kind = i % 4;
            let ph = match kind { 0 => core::f64::consts::FRAC_PI_2, 1 => g.r(0.0, core::f64::consts::FRAC_PI_2 - a), 2 => 0.0, _ => g.r(0.0, 3.1416) };
            let mut at = [g.r(-0.6, 0.6) * scale, g.r(0.05, 0.95) * top, g.r(-0.6, 0.6) * scale];
            let nn = [ph.sin() * th.cos(), ph.cos(), ph.sin() * th.sin()];
            if i % 8 == 4 { at = [0.0, at[1], 0.0]; } // through the axis: rulings
            let (mut r, h) = judge(&b, nn, at, Opt { pts: 12, step_out: std::env::var("RV_OUT").is_ok(), ..PLAIN });
            if let Some(h) = &h { r = format!("{r} VOLS {:?} {:?} cells {}/{}/{} {}/{}/{}", mass(&h[0]), mass(&h[1]), h[0].faces().count(), h[0].edges().count(), h[0].vertices().count(), h[1].faces().count(), h[1].edges().count(), h[1].vertices().count()); }
            let open = nn[1].abs() < a.sin();
            say(&format!("{name}#{seed}.{i} k{kind} {}", if open { "open" } else { "closed" }), &r);
        }
    }
}
/// Where the time goes on one drilled cone.
#[test]
fn timing() {
    let b = zoo().into_iter().find(|z| z.0 == "wide-zhole").unwrap().1.unwrap();
    let body = fin(b.0.clone());
    let cut = SplitPlane { origin: Point3::new(0.2, 0.0, 0.0), normal: UnitVec3::new(Vec3::unit_x(), topo::PoseQueryRead::UnitNorm, band()).unwrap() };
    let t = std::time::Instant::now(); let r = split(&body, &cut, tol()).unwrap(); println!("split {:?}", t.elapsed());
    let SplitPart::Body(h) = r.above else { panic!() };
    let t = std::time::Instant::now(); let _ = topo::validate_geometric(&h, tol()); println!("tier3 {:?}", t.elapsed());
    let t = std::time::Instant::now(); println!("{:?} {:?}", mass(&h), t.elapsed());
    let t = std::time::Instant::now(); let _ = topo::point_in_solid(&h, Point3::new(0.3, 0.8, 0.1), band(), tol()); println!("point {:?}", t.elapsed());
    let t = std::time::Instant::now(); let _ = b.1.vol(400, 48); println!("oracle {:?}", t.elapsed());
}
/// A brick turned by `t` about z: corner at (cx, cy), spanning a along the turned x and b along the turned y.
pub fn rbox(cx: f64, cy: f64, t: f64, a: (f64, f64), b: (f64, f64), z: (f64, f64)) -> (Body<f64>, S) {
    let (c, s) = (t.cos(), t.sin());
    let (body, _) = bx([a, b, z]);
    let m = Affine3::translation(Vec3::new(cx, cy, 0.0)) * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), t);
    let u = c * cx + s * cy; let v = -s * cx + c * cy;
    let h = |n: [f64; 3], b: f64| S::Half(n, b);
    (mv(&body, &m), S::Box([(-9., 9.), (-9., 9.), z]).and(h([c, s, 0.], a.1 + u)).and(h([-c, -s, 0.], -a.0 - u)).and(h([-s, c, 0.], b.1 + v)).and(h([s, -c, 0.], -b.0 - v)))
}
type B = Result<(Body<f64>, S), String>;
fn wide() -> (Body<f64>, S) { rev(&[(0.5, 0.0), (1.0, 1.0)]) }
fn both(name: &str, b: &B, n: [f64; 3], at: [f64; 3]) {
    let b = match b { Ok(b) => b, Err(e) => { say(name, &format!("BUILD {e}")); return; } };
    for (w, n) in [("+", n), ("-", n.map(|x| -x))] { for (p, pose) in [("", None), ("moved", Some(askew()))] {
        let (r, _) = judge(b, n, at, Opt { pose, pts: env("RV_PTS", 24), step_in: env("RV_IN", 0) == 1, step_out: env("RV_OUT", 0) == 1 }); say(&format!("{name}{w}{p}"), &r); } }
}
const X: [f64; 3] = [1.0, 0.0, 0.0];
/// Claims 2-4: touches, corners, edges along the arc.
#[test]
fn contacts() {
    let d = 0.55; let at = [d, 0.0, 0.0]; let q = core::f64::consts::FRAC_PI_4; let o = only();
    let mut run = |name: &str, b: &dyn Fn() -> B, n: [f64; 3], at: [f64; 3]| if name.contains(&o) { both(name, &b(), n, at) };
    // A tooth of wall whose tip touches the arc, the arc else in the pocket.
    for (w, t) in [("left", q + 2.0 * q), ("right", -q)] {
        run(&format!("tooth-{w}"), &|| op('-', bx([(d - 0.1, d + 0.1), (0.35, 0.65), (0.1, 3.0)]), rbox(d, 0.5, t, (0.0, 0.5), (0.0, 0.5), (0.0, 4.0))).and_then(|t| op('-', wide(), t)), X, at);
    }
    for (w, s) in [("left", -1.0), ("right", 1.0)] {
        run(&format!("roundtooth-{w}"), &|| op('-', bx([(d - 0.1, d + 0.1), (0.35, 0.65), (0.1, 3.0)]), cylz(d + s * 0.2, 0.5, 0.2, (0.0, 4.0))).and_then(|t| op('-', wide(), t)), X, at);
        run(&format!("tangenthole-{w}"), &|| op('-', wide(), cylz(d + s * 0.1, 0.5, 0.1, (0.0, 4.0))), X, at);
        run(&format!("tangentpeg-{w}"), &|| op('+', wide(), cylz(d + s * 0.1, 0.5, 0.1, (0.0, 1.4))), X, at);
        let xs = if s > 0.0 { (d, 3.0) } else { (-3.0, d) };
        run(&format!("edgealong-{w}"), &|| op('-', wide(), bx([xs, (0.4, 0.6), (0.1, 3.0)])), X, at);
        run(&format!("edgealong+slot-{w}"), &|| op('-', wide(), bx([xs, (0.2, 0.35), (0.1, 3.0)])).and_then(|b| op('-', b, bx([(-3.0, 3.0), (0.6, 0.7), (0.1, 3.0)]))), X, at);
        run(&format!("edgealongtop-{w}"), &|| op('-', wide(), bx([xs, (0.6, 3.0), (0.1, 3.0)])), X, at);
        run(&format!("bossalong-{w}"), &|| op('+', wide(), bx([if s > 0.0 { (d, d + 0.2) } else { (d - 0.2, d) }, (0.4, 0.6), (0.1, 1.2)])), X, at);
        run(&format!("pocketcorner-{w}"), &|| op('-', wide(), rbox(d, 0.5, if s > 0.0 { -q } else { 3.0 * q }, (0.0, 0.15), (0.0, 0.15), (0.1, 3.0))), X, at);
        run(&format!("bosscorner-{w}"), &|| op('+', wide(), rbox(d, 0.5, if s > 0.0 { -q } else { 3.0 * q }, (0.0, 0.15), (0.0, 0.15), (0.1, 1.2))), X, at);
        run(&format!("pocketcornertop-{w}"), &|| op('-', wide(), bx([if s > 0.0 { (d, 3.0) } else { (-3.0, d) }, (0.7, 3.0), (0.1, 3.0)])), [1.0, 0.3, 0.0], [d, 1.0, 0.0]);
    }
    // The square's opposite corners on the arc: in at one, out at the other.
    run("diamond", &|| op('-', wide(), rbox(d, 0.4, q, (0.0, 0.15), (0.0, 0.15), (0.1, 3.0))), X, at);
    run("2diamonds", &|| op('-', wide(), rbox(d, 0.2, q, (0.0, 0.15), (0.0, 0.15), (0.1, 3.0))).and_then(|b| op('-', b, rbox(d, 0.2 + 0.15 * 2f64.sqrt() + 0.1, q, (0.0, 0.15), (0.0, 0.15), (0.1, 3.0)))), X, at);
    run("diamond-touching-diamond", &|| op('-', wide(), rbox(d, 0.2, q, (0.0, 0.15), (0.0, 0.15), (0.1, 3.0))).and_then(|b| op('-', b, rbox(d, 0.2 + 0.15 * 2f64.sqrt(), q, (0.0, 0.15), (0.0, 0.15), (0.1, 3.0)))), X, at);
    // Corner off the arc by a few eps.
    let e = tol().eps();
    for k in [0.4, 0.9, 1.5, 4.0, 9.0, 30.0, 300.0] { for s in [1.0, -1.0] {
        run(&format!("corneroff{}", s * k), &|| op('-', wide(), rbox(d, 0.5, -q, (0.0, 0.15), (0.0, 0.15), (0.1, 3.0))), X, [d + s * k * e, 0.0, 0.0]);
        run(&format!("holeoff{}", s * k), &|| op('-', wide(), cylz(d + 0.1, 0.5, 0.1, (0.0, 4.0))), X, [d + s * k * e, 0.0, 0.0]);
    } }
    // two pockets a sliver apart along the arc
    for g in [3e-3, 1e-5, 1e-7] { run(&format!("sliverwall{g:e}"), &|| op('-', wide(), bx([(-3., 3.), (0.3, 0.4), (0.1, 3.0)])).and_then(|b| op('-', b, bx([(-3., 3.), (0.4 + g, 0.5), (0.1, 3.0)]))), X, at); }
}
/// Claims 5, 9: near the apex, the axis, the parabola's tilt, on one and both nappes.
#[test]
fn near() {
    let e = tol().eps(); let hp = core::f64::consts::FRAC_PI_2;
    let bodies: Vec<(&str, (Body<f64>, S), f64, f64)> = vec![
        ("whole", rev(&[(1.0, 0.0), (0.0, 1.0)]), hp / 2.0, 1.0),
        ("wide", wide(), 0.5f64.atan(), -1.0),
        ("needle", rev(&[(0.05, 0.0), (0.0, 1.0)]), 0.05f64.atan(), 1.0),
        ("flat", rev(&[(1.0, 0.0), (0.0, 0.05)]), 20f64.atan(), 0.05),
        ("waist", rev(&[(1.0, 0.0), (0.02, 0.98), (1.0, 1.96)]), hp / 2.0, 1.0),
        ("spindle", rev(&[(0.0, 0.0), (0.8, 0.8), (0.0, 1.6)]), hp / 2.0, 1.6)];
    for (name, b, a, apex) in bodies {
        if !name.contains(&only()) { continue; }
        let go = |w: String, n: [f64; 3], at: [f64; 3]| { let (r, _) = judge(&b, n, at, Opt { pts: 14, ..PLAIN }); say(&format!("{name} {w}"), &r); };
        for d in [1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 1e-8, 1e-9, 1e-10, 1e-11] { if d < 3.0 * e { continue; }
            go(format!("axis+{d:e}"), X, [d, 0.0, 0.0]);
            go(format!("steep apex+{d:e}"), [(a * 0.5).cos(), (a * 0.5).sin(), 0.0], [d, apex, 0.0]);
            go(format!("steepz apex-{d:e}"), [0.0, (a * 0.5).sin(), (a * 0.5).cos()], [0.0, apex, -d]);
            go(format!("parab apex+{d:e}"), [a.cos(), a.sin(), 0.0], [d, apex, 0.0]);
            go(format!("parab apex-{d:e}"), [a.cos(), a.sin(), 0.0], [-d, apex, 0.0]);
        }
        let mid = if name == "flat" { 0.02 } else { 0.4 }; let r = if name == "needle" { 0.01 } else { 0.2 };
        for t in [1e-2, 1e-4, 1e-6, 1e-7, 1e-8, 1e-9, 1e-10, 1e-11, 1e-12, 0.0] { for s in [1.0, -1.0] {
            go(format!("tilt{:+e}", s * t), [(a + s * t).cos(), (a + s * t).sin(), 0.0], [r, mid, 0.0]);
        } }
    }
}
/// A boss whose side lies in the cut, under an ellipse and an open conic; and the same by a Boolean.
#[test]
fn flush() {
    let w = wide();
    for (name, t) in [("ellipse", 1.2f64), ("ellipse2", 1.35), ("hyp", 0.3), ("axis", 0.0)] { // plane normal turned t about z from +x
        for wid in [0.2, -0.2] {
            let boss = rbox(0.2, 0.5, t, if wid > 0.0 { (0.0, wid) } else { (wid, 0.0) }, (-0.1, 0.1), (0.1, 1.2));
            let b = op('+', w.clone(), boss);
            both(&format!("flush-{name}{wid}"), &b, [t.cos(), t.sin(), 0.0], [0.2, 0.5, 0.0]);
            if let Ok(b) = b { let half = rbox(0.2, 0.5, t, (0.0, 5.0), (-5.0, 5.0), (-4.0, 4.0));
                say(&format!("flush-{name}{wid} bool"), &match op('-', b, half) { Ok((b, s)) => { let v = sound("cut", &fin(b), &s, &Affine3::identity(), &[], None); if v.is_empty() { "OK".into() } else { format!("BAD {v:?}") } } Err(e) => format!("REFUSE {e}") }); }
        }
    }
}
/// Claim 7: the halves used again.
#[test]
fn reuse() {
    let w = wide(); let a = 0.5f64.atan();
    let cuts: Vec<(&str, [f64; 3], [f64; 3])> = vec![("hyp", X, [0.3, 0.0, 0.0]), ("hyp-tilt", [(a * 0.5).cos(), (a * 0.5).sin(), 0.0], [0.3, 0.5, 0.0]), ("parab", [a.cos(), -a.sin(), 0.0], [0.2, 0.5, 0.0]), ("hypz", [0.0, 0.0, 1.0], [0.0, 0.0, 0.25])];
    let bodies = [("wide", w.clone()), ("whole", rev(&[(1.0, 0.0), (0.0, 1.0)]))];
    for (bn, b) in &bodies { for (cn, n, at) in &cuts {
        if !format!("{bn}/{cn}").contains(&only()) { continue; }
        let (r, h) = judge(b, *n, *at, PLAIN); let Some(h) = h else { say(&format!("{bn}/{cn}"), &r); continue };
        let d = n[0] * at[0] + n[1] * at[1] + n[2] * at[2];
        for (hn, half, s) in [("above", &h[0], b.1.clone().and(S::Half(n.map(|x| -x), -d))), ("below", &h[1], b.1.clone().and(S::Half(*n, d)))] {
            let hb = (topo::Body::clone(half), s);
            let id = format!("{bn}/{cn}/{hn}");
            let say2 = |k: &str, r: Result<(Body<f64>, S), String>| say(&format!("{id} {k}"), &match r { Ok((b, s)) => { let v = sound("res", &fin(b), &s, &Affine3::identity(), &samples(&s, *n, d, 16, 5), Some(s.vol(800, 200))); if v.is_empty() { "OK".into() } else { format!("BAD {v:?}") } } Err(e) => format!("REFUSE {e}") });
            // unite with a box over the arc, cut a pocket across it, drill it
            say2("cut box across arc", op('-', hb.clone(), bx([(-3., 3.), (0.35, 0.45), (0.1, 3.)])));
            say2("cut box in z", op('-', hb.clone(), bx([(0.1, 0.5), (0.3, 0.6), (-3., 3.)])));
            say2("cap box", op('*', hb.clone(), bx([(-3., 3.), (0.3, 0.6), (-3., 3.)])));
            say2("unite box", op('+', hb.clone(), bx([(0.1, 1.5), (0.3, 0.6), (-0.2, 0.2)])));
            say2("cut half by its own plane", op('-', hb.clone(), rbox(at[0], at[1], n[1].atan2(n[0]), (0., 4.), (-4., 4.), (-4., 4.))));
            // rejoin
            if hn == "above" { say2("rejoin", op('+', hb.clone(), (topo::Body::clone(&h[1]), b.1.clone().and(S::Half(*n, d))))); }
            // splits again
            for (pn, pn2, pat) in [("level", [0., 1., 0.], [0., 0.6, 0.]), ("cross-open", [0.2, 0.1, 0.97], [0.3, 0.5, 0.1]), ("cross-tilt", [0.5, 0.8, 0.1], [0.3, 0.5, 0.]), ("beside", *n, [at[0] + 0.1 * n[0], at[1] + 0.1 * n[1], at[2] + 0.1 * n[2]]), ("beside-", *n, [at[0] - 0.1 * n[0], at[1] - 0.1 * n[1], at[2] - 0.1 * n[2]]), ("touch-vertex", [0., 0., 1.], [0.; 3]), ("hair", *n, [at[0] + 1e-6 * n[0], at[1] + 1e-6 * n[1], at[2] + 1e-6 * n[2]]), ("hair-", *n, [at[0] - 1e-6 * n[0], at[1] - 1e-6 * n[1], at[2] - 1e-6 * n[2]])] {
                let (r, _) = judge(&hb, pn2, pat, Opt { pts: 10, ..PLAIN }); say(&format!("{id} split {pn}"), &r);
            }
            for (k, m) in [("move10", Affine3::translation(Vec3::new(10., -10., 10.))), ("turn", askew())] {
                let v = sound("moved", &fin(mv(&hb.0, &m)), &hb.1, &m, &samples(&hb.1, *n, d, 10, 9), Some(hb.1.vol(800, 200))); say(&format!("{id} {k}"), &if v.is_empty() { "OK".into() } else { format!("BAD {v:?}") });
            }
            // tessellate
            for ch in [1e-2, 1e-3, 1e-4] { say(&format!("{id} mesh {ch:e}"), &match catch_unwind(AssertUnwindSafe(|| mesh::tessellate(half, ch, tol()))) { Err(_) => "BAD panic".into(), Ok(Err(e)) => format!("REFUSE {}", short(&format!("{e:?}"))), Ok(Ok(m)) => match mesh::validate::check_mesh(&m) { Ok(()) => format!("OK {} pts", m.positions.len()), Err(e) => format!("BAD {}", short(&format!("{e:?}"))) } }); }
            // shell
            say(&format!("{id} shell"), &match catch_unwind(AssertUnwindSafe(|| topo::shell(half, 0.02, tol(), geom_core::WorkAllowance::ONE))) { Err(_) => "BAD panic".into(), Ok(Err(e)) => format!("REFUSE {} || {}", short(&format!("{e:?}")), e.render(Reading::Build)), Ok(Ok(_)) => "OK".into() });
            // offset each face
            for (f, face) in half.faces() {
                let kind = half.get_surface(face.surface).unwrap().kind();
                let mut c = topo::Body::clone(half); let mv = [topo::ChartMove { faces: vec![f], distance: 0.01 }];
                say(&format!("{id} offset {kind:?}"), &match catch_unwind(AssertUnwindSafe(|| topo::replace_faces_offset(&mut c, &[f], 0.01, tol(), geom_core::WorkAllowance::ONE).map(|_| ()))) { Err(_) => "BAD panic".into(), Ok(Err(e)) => format!("REFUSE {} || {}", short(&format!("{e:?}")), e.render(Reading::Build)), Ok(Ok(())) => match topo::test_support::validate_completed(&c, tol()) { Ok(()) => { let v = mass(&fin(c.clone())); format!("OK {:?} was {:?}", v.map(|x| x.0), mass(half).map(|x| x.0)) }, Err(e) => format!("BAD {}", short(&format!("{e:?}"))) } });
            }
        }
    } }
}

/// Two halves united again: an ellipse cut beside the open ones.
#[test]
fn rejoin() {
    for (name, b) in [("wide", wide()), ("whole", rev(&[(1.0, 0.0), (0.0, 1.0)]))] {
        for (pn, n, at) in [("ellipse", [0.2f64, 0.98, 0.], [0., 0.5, 0.]), ("ellipse2", [0.4, 0.92, 0.], [0., 0.5, 0.]), ("circle", [0., 1., 0.], [0., 0.5, 0.]), ("rulings", [1., 0., 0.], [0., 0.5, 0.]),
            ("hyp", [1., 0., 0.], [0.2, 0., 0.]), ("hyp3", [1., 0.1, 0.], [0.2, 0.5, 0.])] {
            let l = (n[0] * n[0] + n[1] * n[1]).sqrt(); let n = [n[0] / l, n[1] / l, 0.];
            let (r, h) = judge(&b, n, at, Opt { pts: 4, ..PLAIN });
            let Some(h) = h else { say(&format!("{name}/{pn}"), &r); continue };
            let u = topo::union(&h[0], &h[1], tol());
            say(&format!("{name}/{pn} rejoin"), &match u { Ok(topo::BooleanResult::Body(b2)) => format!("OK {:?} of {:?}", mass(&b2.body), mass(&fin(b.0.clone()))), Ok(_) => "BAD empty".into(), Err(e) => format!("REFUSE {} || {}", short(&format!("{e:?}")), e.render(geom_brep::recourse::Reading::Build)) });
        }
    }
}
