//! Review probe of PR 12078. `r12078 <family>...`; every line is a case.
#![allow(clippy::all, clippy::pedantic, clippy::restriction, missing_docs, unreachable_pub, dead_code)]
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::{Band, Point2, Tol, UnitVec3, Vec2, Vec3, Point3, WorkAllowance};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::splitting::{SplitPart, SplitPlane, split};
use topo::{AtRestBody, Body, FaceKey};

type R<X> = Result<X, String>;
const B: geom_brep::recourse::Reading = geom_brep::recourse::Reading::Build;
fn tol() -> Tol { Tol::witness() }
fn band() -> Band { Band::linear(tol()).unwrap() }
fn short(s: String) -> String { s.replace('\n', " ").chars().take(230).collect() }

const GL: [(f64, f64); 4] = [(0.1834346424956498, 0.3626837833783620), (0.5255324099163290, 0.3137066458778873), (0.7966664774136267, 0.2223810344533745), (0.9602898564975363, 0.1012285362903763)];
/// Points of radius under every `(a, b)`'s `a + b y` (over any, for `any`),
/// and before every plane `n·p <= d`.
#[derive(Clone, Debug)]
struct Conv { cones: Vec<(f64, f64)>, any: bool, planes: Vec<([f64; 3], f64)>, y: (f64, f64) }
impl Conv {
    fn off(&self, t: f64) -> Conv { // t outward
        let mut c = self.clone();
        for k in &mut c.cones { k.0 += t * (1.0 + k.1 * k.1).sqrt(); }
        for p in &mut c.planes { p.1 += t; }
        c.y = (c.y.0 - 2.0 * t.abs(), c.y.1 + 2.0 * t.abs());
        c
    }
    fn with(&self, o: &Conv) -> Conv { let mut c = self.clone(); c.planes.extend(o.planes.clone()); if c.cones.is_empty() { c.cones = o.cones.clone(); c.any = o.any; } c }
    fn vol(&self) -> f64 {
        // y range cut by the horizontal planes
        let (mut lo, mut hi) = self.y;
        for (n, d) in &self.planes { if n[0] == 0.0 && n[2] == 0.0 { if n[1] > 0.0 { hi = hi.min(d / n[1]) } else { lo = lo.max(d / n[1]) } } }
        if hi <= lo { return 0.0; }
        let ny = 4000;
        let mut sum = 0.0;
        for i in 0..ny {
            let y = lo + (hi - lo) * (i as f64 + 0.5) / ny as f64;
            let it = self.cones.iter().map(|c| c.0 + c.1 * y);
            let r = if self.cones.is_empty() { 50.0 } else if self.any { it.fold(f64::MIN, f64::max) } else { it.fold(f64::MAX, f64::min) };
            if r <= 0.0 { continue; }
            // The slice's kinks: where a plane's chord meets the disc or another chord.
            let ls: Vec<([f64; 2], f64)> = self.planes.iter().filter(|(n, _)| n[0] != 0.0 || n[2] != 0.0).map(|(n, d)| ([n[0], n[2]], d - n[1] * y)).collect();
            let mut at = vec![-r, r];
            for (k, (n, d)) in ls.iter().enumerate() {
                let l2 = n[0] * n[0] + n[1] * n[1];
                let disc = r * r * l2 - d * d;
                if disc > 0.0 { let q = disc.sqrt(); at.push((n[0] * d - n[1] * q) / l2); at.push((n[0] * d + n[1] * q) / l2); }
                for (m, e) in &ls[k + 1..] { let det = n[0] * m[1] - n[1] * m[0]; if det.abs() > 1e-12 { at.push((d * m[1] - e * n[1]) / det); } }
            }
            let mut at: Vec<f64> = at.into_iter().filter(|x| x.abs() <= r).map(|x| (x / r).asin()).collect();
            at.sort_by(f64::total_cmp);
            let mut s = 0.0;
            for p in at.windows(2) {
                let (a0, a1) = (p[0], p[1]);
                if a1 - a0 < 1e-14 { continue; }
                for (g, wt) in GL { for g in [-g, g] {
                    let a = 0.5 * (a0 + a1) + 0.5 * (a1 - a0) * g;
                    let (x, w) = (r * a.sin(), r * a.cos());
                    let (mut z0, mut z1) = (-w, w);
                    for (n, d) in &ls { if n[1] != 0.0 { let z = (d - n[0] * x) / n[1]; if n[1] > 0.0 { z1 = z1.min(z) } else { z0 = z0.max(z) } } else if n[0] * x > *d { z1 = f64::MIN; } }
                    if z1 > z0 { s += wt * (z1 - z0) * w * 0.5 * (a1 - a0); }
                } }
            }
            sum += s;
        }
        sum * (hi - lo) / ny as f64
    }
}
/// A block, less a pit.
#[derive(Clone, Debug)]
struct Shape { on: Conv, pit: Option<Conv> }
impl Shape {
    fn of(on: Conv) -> Shape { Shape { on, pit: None } }
    fn off(&self, t: f64) -> Shape { Shape { on: self.on.off(t), pit: self.pit.as_ref().map(|p| p.off(-t)) } }
    fn vol(&self) -> f64 { self.on.vol() - self.pit.as_ref().map_or(0.0, |p| p.with(&self.on).vol()) }
}

fn rev(pts: &[(f64, f64)], turn: Revolution<f64>) -> R<AtRestBody<f64>> {
    let lp = ProfileLoop::polygon(pts.iter().map(|&(x, y)| Point2::new(x, y)));
    let p = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()).map_err(|e| short(format!("profile {e:?}")))?;
    let axis = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    Ok(revolve(&p, axis, turn, tol()).map_err(|e| short(format!("revolve {e:?}")))?.body)
}
fn norm(n: [f64; 3]) -> [f64; 3] { let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt(); n.map(|x| x / l) }
/// The part of `body` where `n·p <= d` (or past it).
fn cut(body: &AtRestBody<f64>, (n, d): ([f64; 3], f64), past: bool) -> R<AtRestBody<f64>> {
    let v = Vec3::new(n[0], n[1], n[2]);
    let normal = UnitVec3::new(v, topo::PoseQueryRead::UnitNorm, band()).map_err(|e| format!("{e:?}"))?;
    let pl = SplitPlane { origin: Point3::origin() + v * d, normal };
    let r = split(body, &pl, tol()).map_err(|e| short(format!("split: {}", e.render(B))))?;
    match if past { r.above } else { r.below } { SplitPart::Body(b) => Ok(b), _ => Err("split: empty".into()) }
}
fn faces_on(body: &Body<f64>, (n, d): ([f64; 3], f64)) -> Vec<(FaceKey, f64)> {
    let v = Vec3::new(n[0], n[1], n[2]);
    body.faces().filter_map(|(k, _)| match body.face_surface(k) {
        Ok(geom::Surface::Plane { frame, .. }) => {
            let a = frame.axis().dot(v);
            (a.abs() > 1.0 - 1e-9 && ((frame.origin() - Point3::origin()).dot(v) - d).abs() < 1e-5).then_some((k, a.signum()))
        }
        _ => None,
    }).collect()
}
fn step(b: &AtRestBody<f64>) -> R<AtRestBody<f64>> {
    let text = step_export::step_string(b, &step_export::StepOptions::default(), tol()).map_err(|e| short(format!("export: {e:?}")))?;
    match step_import::import_step(&text, &step_import::ImportOptions::default(), tol()) {
        Ok(step_import::StepImport::Solid { body, .. }) => Ok(body),
        Ok(_) => Err("import: not one solid".into()),
        Err(e) => Err(short(format!("import: {}", e.render()))),
    }
}
fn census(b: &Body<f64>) -> (usize, usize, usize) { (b.faces().count(), b.edges().count(), b.vertices().count()) }
fn check(b: AtRestBody<f64>, want: f64) -> String {
    if let Err(e) = topo::validate_geometric(&b, tol()) { return short(format!("INVALID {e:?}")); }
    let m = match b.measure(topo::test_support::pinned_resolution::<f64>(tol())) { Ok(m) => m.enclosure, Err(e) => return short(format!("UNMEASURED {e:?}")) };
    let gap = (m.volume - want).abs();
    let ok = gap <= m.volume_pad + 1e-6 * want.abs().max(0.01) + 20.0 * tol().eps();
    format!("{} vol {:.8} want {:.8} gap {:.1e} pad {:.1e}", if ok { "OK" } else { "WRONG" }, m.volume, want, gap, m.volume_pad)
}
fn moves(body: &Body<f64>, out: f64) -> Vec<topo::ChartMove<f64>> {
    let mut c: Vec<(topo::SurfaceKey, topo::ChartMove<f64>)> = vec![];
    for (k, f) in body.faces() {
        match c.iter_mut().find(|(s, _)| *s == f.surface) {
            Some((_, m)) => m.faces.push(k),
            None => c.push((f.surface, topo::ChartMove { faces: vec![k], distance: f.sense.signed(out) })),
        }
    }
    c.into_iter().map(|(_, m)| m).collect()
}
fn guard(f: impl FnOnce() -> R<String>) -> String {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(s)) => s,
        Ok(Err(s)) => format!("REFUSE {s}"),
        Err(p) => format!("PANIC {}", short(p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default())),
    }
}
fn fin(b: Body<f64>) -> AtRestBody<f64> { topo::test_support::finished("the result", b, tol()) }
fn go_move(b: &AtRestBody<f64>, at: ([f64; 3], f64), d: f64, want: f64) -> String {
    guard(|| {
        let mut w = Body::clone(b);
        let fs = faces_on(&w, at);
        let [(f, s)] = fs[..] else { return Err(format!("probe: {} faces", fs.len())) };
        topo::replace_face_offset(&mut w, f, s * d, tol(), WorkAllowance::ONE).map_err(|e| short(format!("move: {}", e.render(B))))?;
        Ok(check(fin(w), want))
    })
}
fn go_all(b: &AtRestBody<f64>, out: f64, axial: bool, want: f64) -> String {
    guard(|| {
        let mut w = Body::clone(b);
        let m = moves(&w, out);
        if axial { topo::offset_charts_together(&mut w, &m, band(), tol()).map(|_| ()) } else { topo::offset_surfaces_together(&mut w, &m, band(), tol(), WorkAllowance::ONE).map(|_| ()) }
            .map_err(|e| short(format!("all: {}", e.render(B))))?;
        Ok(check(fin(w), want))
    })
}
fn go_shell(b: &AtRestBody<f64>, t: f64, open: &[([f64; 3], f64)], want: f64) -> String {
    guard(|| {
        let fs: Vec<FaceKey> = open.iter().flat_map(|p| faces_on(b, *p)).map(|f| f.0).collect();
        if fs.len() < open.len() { return Err("probe: an open face is missing".into()) }
        let s = topo::shell_open(b, t, &fs, tol(), WorkAllowance::ONE).map_err(|e| short(format!("shell: {}", e.render(B))))?;
        Ok(check(s.body, want))
    })
}
struct Rng(u64);
impl Rng { fn u(&mut self) -> f64 { self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((self.0 >> 11) as f64) / (1u64 << 53) as f64 } fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() } }

const UP: [f64; 3] = [0.0, 1.0, 0.0];
const DN: [f64; 3] = [0.0, -1.0, 0.0];
/// A cone `r = a + b y` over `[0, h]`.
fn cone(a: f64, b: f64, h: f64) -> (Vec<(f64, f64)>, Conv) {
    let mut p = vec![];
    let r = |y: f64| (a + b * y).max(0.0);
    p.push((0.0, 0.0));
    if r(0.0) > 1e-12 { p.push((r(0.0), 0.0)); }
    if r(h) > 1e-12 { p.push((r(h), h)); }
    p.push((0.0, h));
    (p, Conv { cones: vec![(a, b)], any: false, planes: vec![(DN, 0.0), (UP, h)], y: (0.0, h) })
}
fn wedge(turn: f64) -> Vec<([f64; 3], f64)> { // turn < pi, about +x mirrored in z
    let g = turn / 2.0;
    vec![([-g.sin(), 0.0, g.cos()], 0.0), ([-g.sin(), 0.0, -g.cos()], 0.0)]
}
const CONES: [(&str, f64, f64, f64); 7] = [
    ("whole", 1.0, -1.0, 1.0), ("tipdown", 0.0, 1.0, 1.0), ("needle", 0.2, -0.2, 1.0), ("flat", 1.0, -4.0, 0.25),
    ("narrow", 1.0, -0.5, 1.0), ("widen", 0.5, 0.5, 1.0), ("nearly", 1.0, -0.98, 1.0),
];

fn describe(tag: &str, b: &Body<f64>) {
    println!("  {tag}: census {:?} valid {:?}", census(b), topo::validate_geometric(b, tol()).is_ok());
    for (k, e) in b.edges() {
        let Some(c) = b.get_curve_geom(e.curve).and_then(topo::CurveGeom::certified) else { println!("   {k:?} scaffold"); continue };
        let (t0, t1) = c.params();
        let f = |p: Point3<f64>| format!("({:.4},{:.4},{:.4})", p.x, p.y, p.z);
        let kind = match c.carrier() { geom::Curve3::Line(_) => "line", geom::Curve3::Circle(_) => "circle", geom::Curve3::Ellipse(_) => "ellipse", geom::Curve3::Nurbs(_) => "nurbs", _ => "other" };
        println!("   {k:?} {kind} {} -> {} -> {}", f(c.carrier().eval(t0)), f(c.carrier().mid_point(t0, t1)), f(c.carrier().eval(t1)));
    }
}
/// A plane's cut of a cone moved, told in full.
fn one(name: &str, phi: f64, psi: f64, sg: f64, d0: f64, d1: f64, past: bool) {
    let (_, a, b, h) = CONES.into_iter().find(|c| c.0 == name).unwrap();
    let nn = norm([phi.sin() * psi.cos(), sg * phi.cos(), phi.sin() * psi.sin()]);
    let (pts, base) = cone(a, b, h);
    let side = |d: f64| if past { (nn.map(|x| -x), -d) } else { (nn, d) };
    let vol = |d: f64| { let mut c = base.clone(); c.planes.push(side(d)); c.vol() };
    let solid = rev(&pts, Revolution::Full).unwrap();
    let half = cut(&solid, (nn, d0), past).unwrap();
    println!("{name} phi {phi} psi {psi} up {sg} {d0} -> {d1} past {past}");
    println!("  start: {}", check(half.clone(), vol(d0)));
    describe("start", &half);
    match cut(&solid, (nn, d1), past) { Ok(t) => { println!("  target, cut there: {}", check(t.clone(), vol(d1))); describe("target", &t) } Err(e) => println!("  target: {e}") }
    let mut w = Body::clone(&half);
    let (f, s) = faces_on(&w, (nn, d0))[0];
    match topo::replace_face_offset(&mut w, f, s * (d1 - d0), tol(), WorkAllowance::ONE) {
        Ok(_) => { describe("moved", &w); println!("  moved: {}", guard(|| Ok(check(fin(w.clone()), vol(d1))))); }
        Err(e) => println!("  moved: REFUSE {}", e.render(B)),
    }
}
/// One cut face moved far, at any tilt.
fn fam_move(n: usize, seed: u64, through_step: bool) {
    let mut g = Rng(seed);
    for i in 0..n {
        let (name, a, b, h) = CONES[(g.u() * 7.0) as usize];
        let alpha = b.abs().atan();
        // the normal's angle off the axis: a parabola at pi/2 - alpha
        let par = FRAC_PI_2 - alpha;
        let phi = match (g.u() * 4.0) as usize { 0 => FRAC_PI_2, 1 => par + 10f64.powf(g.r(-7.0, -1.0)) * if g.u() < 0.4 { -1.0 } else { 1.0 }, _ => g.r(par * 0.8, FRAC_PI_2) };
        let psi = g.r(0.0, TAU);
        let sg = if g.u() < 0.5 { 1.0 } else { -1.0 };
        let nn = norm([phi.sin() * psi.cos(), sg * phi.cos(), phi.sin() * psi.sin()]);
        let rm = a.max(a + b * h);
        // a point the plane passes: within the solid
        let mut pick = |g: &mut Rng| { let y = g.r(0.0, h); let r = (a + b * y) * g.r(-0.95, 0.95); let q = g.r(0.0, TAU); nn[0] * r * q.cos() + nn[1] * y + nn[2] * r * q.sin() };
        let d0 = pick(&mut g);
        let d1 = if g.u() < 0.3 { d0 + rm * g.r(-0.05, 0.05) } else { pick(&mut g) };
        let past = g.u() < 0.5;
        let (pts, base) = cone(a, b, h);
        let what = format!("move#{i} {name} phi-par {:+.2e} phi {phi:.12} psi {psi:.6} up {sg} d {d0:.9}->{d1:.9} past {past}", phi - par);
        let solid = match rev(&pts, Revolution::Full) { Ok(s) => s, Err(e) => { println!("{what} | BUILD {e}"); continue } };
        let half = match catch_unwind(AssertUnwindSafe(|| cut(&solid, (nn, d0), past))) { Ok(Ok(h)) => h, Ok(Err(e)) => { println!("{what} | BUILD {e}"); continue }, Err(_) => { println!("{what} | BUILD panic"); continue } };
        let side = if past { (nn.map(|x| -x), -d1) } else { (nn, d1) };
        let mut c = base.clone(); c.planes.push(side);
        let want = c.vol();
        let half = if through_step { match step(&half) { Ok(b) => b, Err(e) => { println!("{what} | STEP {e}"); continue } } } else { half };
        let got = go_move(&half, (nn, d0), d1 - d0, want);
        let mut line = got.clone();
        if !got.starts_with("OK") {
            let same = catch_unwind(AssertUnwindSafe(|| cut(&solid, (nn, d1), past))).ok().and_then(|r| r.ok()).map(|t| (census(&t) == census(&half), topo::validate_geometric(&t, tol()).is_ok()));
            line = format!("[target same shape: {same:?}] {got}");
        }
        println!("{what} | {line}");
    }
}
fn cuts_of(name: &str) -> Vec<(String, Vec<(f64, f64)>, Conv, Vec<([f64; 3], f64)>)> { let _ = name; vec![] }

/// Bodies: a name, the body, its shape.
fn bodies() -> Vec<(String, R<AtRestBody<f64>>, Shape)> {
    let mut out = vec![];
    // cones cut once, twice
    let cutsets: Vec<(&str, Vec<([f64; 3], f64)>)> = vec![
        ("flat.3", vec![([1.0, 0.0, 0.0], 0.3)]),
        ("flat-.3", vec![([-1.0, 0.0, 0.0], -0.1)]),
        ("para+", vec![(norm([1.0, 1.0, 0.0]), 0.55)]),
        ("steep", vec![(norm([1.0, 0.3, 0.2]), 0.4)]),
        ("lean-", vec![(norm([1.0, -0.4, 0.0]), 0.2)]),
        ("slab", vec![([1.0, 0.0, 0.0], 0.3), ([-1.0, 0.0, 0.0], 0.25)]),
        ("corner90", vec![([1.0, 0.0, 0.0], 0.2), ([0.0, 0.0, 1.0], 0.25)]),
        ("corner60", vec![([1.0, 0.0, 0.0], 0.2), ([0.5, 0.0, 0.75f64.sqrt()], 0.2)]),
        ("corner20", vec![([1.0, 0.0, 0.0], 0.2), ([20f64.to_radians().cos(), 0.0, 20f64.to_radians().sin()], 0.2)]),
        ("corner150", vec![([1.0, 0.0, 0.0], 0.1), ([150f64.to_radians().cos(), 0.0, 150f64.to_radians().sin()], 0.1)]),
        ("tilted2", vec![(norm([1.0, 0.2, 0.0]), 0.25), (norm([0.0, 0.3, 1.0]), 0.25)]),
        ("tri", (0..3).map(|k| { let a = TAU * k as f64 / 3.0; ([a.cos(), 0.0, a.sin()], 0.22) }).collect()),
    ];
    for (cn, a, b, h) in CONES { if cn == "nearly" { continue }
        let s = if cn == "needle" { 0.2 } else { 1.0 };
        for (kn, ks) in &cutsets {
            let (pts, mut c) = cone(a, b, h);
            let mut body = rev(&pts, Revolution::Full);
            for (n, d) in ks { let k = (*n, d * s); body = body.and_then(|x| catch_unwind(AssertUnwindSafe(|| cut(&x, k, false))).unwrap_or(Err("panic".into()))); c.planes.push(k); }
            out.push((format!("{cn}/{kn}"), body, Shape::of(c)));
        }
        for deg in [40.0, 90.0, 120.0, 170.0f64] {
            let (pts, mut c) = cone(a, b, h);
            c.planes.extend(wedge(deg.to_radians()));
            out.push((format!("{cn}/wedge{deg}"), rev(&pts, Revolution::Partial(deg.to_radians())), Shape::of(c)));
        }
    }
    // two tips on one wedge, and an uneven one
    for deg in [90.0, 130.0f64] { for (nm, y0) in [("bicone", 0.5), ("biconeskew", 0.2)] {
        let pts = [(0.0, 0.0), (0.6, y0), (0.0, 1.0)];
        let mut c = Conv { cones: vec![(0.0, 0.6 / y0), (0.6 / (1.0 - y0), -0.6 / (1.0 - y0))], any: false, planes: wedge(deg.to_radians()), y: (0.0, 1.0) };
        c.y = (0.0, 1.0);
        out.push((format!("{nm}/wedge{deg}"), rev(&pts, Revolution::Partial(deg.to_radians())), Shape::of(c)));
    } }
    // chamfered prisms: n flats, uneven too, both ends or one, pointed
    for (nm, n, top) in [("nut3", 3, 0.9), ("nut4", 4, 0.95), ("nut5", 5, 0.95), ("nut8", 8, 0.97), ("nut6low", 6, 1.05)] {
        // chamfer r = top + (1 - y): 45 degrees, blank to 1.35 or past the corners
        let rc = 1.0 / (PI / n as f64).cos() + 0.1;
        let pts = [(0.0, 0.0), (rc, 0.0), (rc, 1.0 - (rc - top)), (top, 1.0), (0.0, 1.0)];
        let mut c = Conv { cones: vec![(top + 1.0, -1.0), (rc, 0.0)], any: false, planes: vec![(DN, 0.0), (UP, 1.0)], y: (0.0, 1.0) };
        if pts[2].1 <= 0.05 { continue }
        let mut body = rev(&pts, Revolution::Full);
        for k in 0..n { let a = 0.1 + TAU * k as f64 / n as f64; let p = ([a.cos(), 0.0, a.sin()], 1.0); body = body.and_then(|x| catch_unwind(AssertUnwindSafe(|| cut(&x, p, false))).unwrap_or(Err("panic".into()))); c.planes.push(p); }
        out.push((nm.into(), body, Shape::of(c)));
    }
    for turn in [0.0, 1e-3, 5.0, 15.0, 29.9f64] { // the PR's own nut, its hexagon turned against the cone's seam
        let mut c = Conv { cones: vec![(1.95, -1.0), (1.35, 0.0)], any: false, planes: vec![(DN, 0.0), (UP, 1.0)], y: (0.0, 1.0) };
        let mut body = rev(&[(0.0, 0.0), (1.35, 0.0), (1.35, 0.6), (0.95, 1.0), (0.0, 1.0)], Revolution::Full);
        for k in 0..6 { let a = PI / 6.0 + turn.to_radians() + TAU * k as f64 / 6.0; let p = ([a.cos(), 0.0, a.sin()], 1.0); body = body.and_then(|x| catch_unwind(AssertUnwindSafe(|| cut(&x, p, false))).unwrap_or(Err("panic".into()))); c.planes.push(p); }
        out.push((format!("hexnut-turned{turn}"), body, Shape::of(c)));
    }
    { // a pencil: a hexagonal prism under a whole cone, the flats off centre
        let pts = [(0.0, 0.0), (1.5, 0.0), (1.5, 0.5), (0.0, 2.0)];
        let mut c = Conv { cones: vec![(2.0, -1.0), (1.5, 0.0)], any: false, planes: vec![(DN, 0.0)], y: (0.0, 2.0) };
        let mut body = rev(&pts, Revolution::Full);
        for k in 0..6 { let a = TAU * k as f64 / 6.0; let p = ([a.cos(), 0.0, a.sin()], 1.0 + 0.01 * k as f64); body = body.and_then(|x| cut(&x, p, false)); c.planes.push(p); }
        out.push(("pencil".into(), body, Shape::of(c)));
    }
    // blocks with a pit
    let block = |x: (f64, f64)| (sweep::test_support::brick::<f64>(x, (0.0, 1.0), (-1.2, 1.2), tol()), Conv { cones: vec![], any: false, planes: vec![(DN, 0.0), (UP, 1.0), ([1.0, 0.0, 0.0], x.1), ([-1.0, 0.0, 0.0], -x.0), ([0.0, 0.0, 1.0], 1.2), ([0.0, 0.0, -1.0], 1.2)], y: (0.0, 1.0) });
    let sub = |a: Body<f64>, b: R<AtRestBody<f64>>| -> R<AtRestBody<f64>> { let b = b?; let a = fin(a); match topo::subtract(&a, &b, tol()) { Ok(topo::BooleanResult::Body(x)) => Ok(x.body.clone()), Ok(_) => Err("subtract: no body".into()), Err(e) => Err(short(format!("subtract: {e}"))) } };
    // a conical pit, tip at y = 0.4, r = y - 0.4; cut by the side at x = 1.2 (whole) or 0.3 (flat)
    for (nm, x) in [("pit", (-1.2, 1.2)), ("pitflat", (-1.2, 0.3)), ("pitcorner", (-0.35, 0.3))] {
        let (bk, bc) = block(x);
        let pit = rev(&[(0.0, 0.4), (1.1, 1.5), (0.0, 1.5)], Revolution::Full);
        out.push((nm.into(), sub(bk, pit), Shape { on: bc, pit: Some(Conv { cones: vec![(-0.4, 1.0)], any: false, planes: vec![], y: (0.0, 1.0) }) }));
    }
    for deg in [90.0, 120.0f64] { // a wedge-shaped pit, its tip in the block
        let (bk, bc) = block((-1.2, 1.2));
        let pit = rev(&[(0.0, 0.4), (1.1, 1.5), (0.0, 1.5)], Revolution::Partial(deg.to_radians()));
        let (s, c) = deg.to_radians().sin_cos(); let _ = (s, c);
        out.push((format!("pitwedge{deg}"), sub(bk, pit), Shape { on: bc, pit: Some(Conv { cones: vec![(-0.4, 1.0)], any: false, planes: wedge(deg.to_radians()), y: (0.0, 1.0) }) }));
        // closed inside: a void
        let (bk, bc) = block((-1.2, 1.2));
        let v = rev(&[(0.0, 0.3), (0.4, 0.7), (0.0, 0.7)], Revolution::Partial(deg.to_radians()));
        let mut p = Conv { cones: vec![(-0.3, 1.0)], any: false, planes: wedge(deg.to_radians()), y: (0.0, 1.0) }; p.planes.push((UP, 0.7));
        out.push((format!("voidwedge{deg}"), sub(bk, v), Shape { on: bc, pit: Some(p) }));
    }
    // a cone with a quarter bitten out of it past its axis, so that the bite's corner is re-entrant
    for (cn, a, b, h) in CONES { if cn == "nearly" { continue }
        let k = if cn == "needle" { 0.2 } else { 1.0 };
        for (nm, x, z) in [("bitepast", -0.1, -0.15), ("biteshort", 0.1, 0.15)] {
            let (pts, c) = cone(a, b, h);
            let box_ = sweep::test_support::brick::<f64>((x * k, 3.0), (-1.0, 2.0), (z * k, 3.0), tol());
            let body = rev(&pts, Revolution::Full).and_then(|s| match topo::subtract(&s, &fin(box_), tol()) { Ok(topo::BooleanResult::Body(x)) => Ok(x.body.clone()), Ok(_) => Err("subtract: no body".into()), Err(e) => Err(short(format!("subtract: {e}"))) });
            out.push((format!("{cn}/{nm}"), body, Shape { on: c, pit: Some(Conv { cones: vec![], any: false, planes: vec![([-1.0, 0.0, 0.0], -x * k), ([0.0, 0.0, -1.0], -z * k)], y: (0.0, h) }) }));
        }
    }
    for (nm, x1) in [("csk", 1.2), ("cskflat", 0.5), ("cskflatdeep", 0.35)] { // countersunk hole of radius .3, mouth .7
        let (bk, bc) = block((-1.2, x1));
        let pit = rev(&[(0.0, -0.2), (0.3, -0.2), (0.3, 0.6), (0.8, 1.1), (0.0, 1.1)], Revolution::Full);
        out.push((nm.into(), sub(bk, pit), Shape { on: bc, pit: Some(Conv { cones: vec![(0.3, 0.0), (-0.3, 1.0)], any: true, planes: vec![], y: (0.0, 1.0) }) }));
    }
    out
}
fn fam_bodies(filter: &str, via: bool, ts: &[f64], doors: &str) {
    for (name, body, shape) in bodies() {
        if !name.contains(filter) { continue }
        let v = shape.vol();
        let b = match body { Ok(b) => b, Err(e) => { println!("{name} | BUILD {e}"); continue } };
        println!("{name} | itself {:?} {}", census(&b), guard(|| Ok(check(b.clone(), v))));
        let b = if via { match step(&b) { Ok(b) => b, Err(e) => { println!("{name} | STEP {e}"); continue } } } else { b };
        let s = if name.starts_with("needle") { 0.2 } else { 1.0 };
        for t in ts { let t = t * s;
            let inner = shape.off(-t).vol();
            if doors.contains('s') { println!("{name} shell {t} | {}", go_shell(&b, t, &[], v - inner)); }
            if doors.contains('g') { println!("{name} general in {t} | {}", go_all(&b, -t, false, inner)); println!("{name} general out {t} | {}", go_all(&b, t, false, shape.off(t).vol())); }
            if doors.contains('a') { println!("{name} axial in {t} | {}", go_all(&b, -t, true, inner)); println!("{name} axial out {t} | {}", go_all(&b, t, true, shape.off(t).vol())); }
            if doors.contains('o') { for (k, p) in shape.on.planes.iter().enumerate() {
                let mut c = shape.off(-t); c.on.planes[k].1 += t; 
                println!("{name} open {k} {t} | {}", go_shell(&b, t, &[*p], v - c.vol()));
            } }
        }
    }
}
/// The cut face and the top part by `g` at the hyperbola's vertex and cross past `t*`.
fn fam_cross(via: bool) {
    // r = 1 - y/2 to y = 1; cut x <= .5 + g ; moved: crosses once t (sqrt(5)/2 - 1/2 ... ) see `star`
    for g in [0.02, 0.005] {
        // top radius after t: 1 - (1 - t)/2 - t*sqrt(1.25); the cut: .5 + g - t
        let star = g / (1.0 + 0.5 - 1.25f64.sqrt());
        let (pts, mut c) = cone(1.0, -0.5, 1.0);
        let k = ([-1.0, 0.0, 0.0], 0.5 + g); c.planes.push(k);
        let b = match rev(&pts, Revolution::Full).and_then(|b| cut(&b, k, false)).and_then(|b| if via { step(&b) } else { Ok(b) }) { Ok(b) => b, Err(e) => { println!("cross {g} | BUILD {e}"); continue } };
        for d in [-1e-2, -1e-3, -1e-4, -1e-5, -1e-6, -1e-7, -3e-8, -1e-8, -1e-9, 0.0, 1e-9, 1e-8, 3e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2] {
            let t = star + d; if t <= 0.0 { continue }
            println!("cross g {g} t* {star:.6} {d:+.0e} via {via} | {}", go_shell(&b, t, &[], c.vol() - c.off(-t).vol()));
        }
    }
}
/// A wedge of a whole cone against other sizes: which turns hollow.
fn fam_turns() {
    for up in [true, false] { for (r, h) in [(1.0, 1.0), (0.2, 1.0), (1.0, 0.25), (0.0625, 0.125)] { for deg in [30.0, 60.0, 90.0, 120.0, 150.0, 175.0, 179.0, 181.0, 200.0, 270.0, 330.0f64] {
        let (a, b) = if up { (r, -r / h) } else { (0.0, r / h) };
        let (pts, mut c) = cone(a, b, h);
        let t = 0.06 * r.min(h);
        let turn = deg.to_radians();
        let body = match rev(&pts, Revolution::Partial(turn)) { Ok(b) => b, Err(e) => { println!("turn {deg} r {r} h {h} up {up} | BUILD {e}"); continue } };
        let want = if deg < 180.0 { c.planes.extend(wedge(turn)); c.vol() - c.off(-t).vol() } else {
            // the cone in, less the complement's wedge moved out
            let whole = c.off(-t).vol(); let mut w = c.off(-t); for (n, d) in wedge(TAU - turn) { w.planes.push((n, d + t)); }
            c.vol() * turn / TAU - (whole - w.vol()) };
        println!("turn {deg} r {r} h {h} up {up} t {t} | {}", go_shell(&body, t, &[], want));
    } } }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize, d: f64| a.get(i).and_then(|s| s.parse::<f64>().ok()).unwrap_or(d);
    let w = |i: usize| a.get(i).cloned().unwrap_or_default();
    let t0 = std::time::Instant::now();
    match a.first().map(String::as_str) {
        Some("move") => fam_move(n(1, 100.0) as usize, n(2, 1.0) as u64, w(3) == "step"),
        Some("bodies") => fam_bodies(&w(1), w(2) == "step", &w(4).split(',').filter_map(|x| x.parse().ok()).collect::<Vec<_>>(), &w(3)),
        Some("cross") => fam_cross(w(1) == "step"),
        Some("one") => one(&w(1), n(2, 0.0), n(3, 0.0), n(4, 1.0), n(5, 0.0), n(6, 0.0), w(7) == "past"),
        Some("turns") => fam_turns(),
        Some("gate") => topo::shell::gate_probe::a_cut_holds_every_stretch_of_the_line_that_the_face_covers(),
        _ => println!("r12078: move N SEED [step] | bodies FILTER native|step DOORS T,T | cross [step] | turns"),
    }
    eprintln!("{:.1} s", t0.elapsed().as_secs_f64());
}
