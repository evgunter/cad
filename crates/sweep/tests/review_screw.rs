//! Reviewer probes, never merged. `review_screw <mode> [args]`.
#![allow(warnings, clippy::all, clippy::pedantic)]
use std::time::Instant;
use geom::surfaces::screw::general_routes_of;
use geom::surfaces::screw_fit::{certify_screw, fit_section, turn_spans, wall};
use geom::{Curve3, Frame, Screw, SweptByScrew};
use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec2, Vec3, Band, Interval};
use profile::{ConstructedProfile, Open, PlanarChain, SketchPlane, Start, ValidatedProfile};
use sweep::{screw_sweep, RevolveAxis, ScrewSection, ScrewSweepError, ScrewSwept};
use topo::{Isometry, Reflection};

fn tol() -> Tol { Tol::witness() }
fn p2(x: f64, y: f64) -> Point2<f64> { Point2::new(x, y) }
fn axis(x: f64) -> RevolveAxis<f64> { RevolveAxis { origin: p2(x, 0.0), dir: Vec2::new(0.0, 1.0) } }

struct Rng(u64);
impl Rng {
    fn n(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.n() }
    fn lr(&mut self, a: f64, b: f64) -> f64 { (self.r(a.ln(), b.ln())).exp() }
    fn dir(&mut self) -> Vec3<f64> { loop { let v = Vec3::new(self.r(-1.,1.), self.r(-1.,1.), self.r(-1.,1.)); let n = v.norm_squared(); if n > 0.01 && n < 1.0 { return v } } }
}
fn long(v: Vec3<f64>) -> f64 { v.norm_squared().sqrt() }

pub fn bulged(at: &[(f64, f64, f64)], plane: SketchPlane<f64>) -> Result<ValidatedProfile<f64>, String> {
    let lp = profile::test_support::bulge_loop(at.iter().map(|&(x, y, b)| (p2(x, y), b)).collect());
    profile::Profile::new(plane, vec![lp]).validate(tol()).map_err(|e| format!("{e}"))
}
fn outline(at: &[(f64, f64)]) -> PlanarChain<f64> {
    let mut path = Open.at(p2(at[0].0, at[0].1)).line_to(p2(at[1].0, at[1].1), tol()).unwrap();
    for &(x, y) in &at[2..] { path = path.line_to(p2(x, y), tol()).unwrap(); }
    path.end(tol()).unwrap().chain
}
const R: f64 = 3.0e-3; const P: f64 = 1.0e-3; const DEPTH: f64 = 0.541_265_877e-3;
fn rod(turns: f64) -> Result<ScrewSwept<f64>, ScrewSweepError> {
    let c = outline(&[(R, 0.0), (R, 0.125 * P), (R - DEPTH, 0.4375 * P), (R - DEPTH, 0.6875 * P), (R, P)]);
    screw_sweep(ScrewSection::Around { outline: &c, plane: SketchPlane::zx(), axis: axis(0.0) }, P, turns, tol())
}
fn sq(x: f64, w: f64, h: f64) -> Vec<(f64, f64, f64)> { let (a, b) = (0.5 * w, 0.5 * h); vec![(x - a, -b, 0.), (x + a, -b, 0.), (x + a, b, 0.), (x - a, b, 0.)] }
fn beside(at: &[(f64, f64, f64)], climb: f64, turns: f64) -> Result<ScrewSwept<f64>, String> {
    let pr = bulged(at, SketchPlane::zx())?;
    screw_sweep(ScrewSection::Beside { profile: &pr, axis: axis(0.0) }, climb, turns, tol()).map_err(|e| format!("{e}"))
}
fn spring(turns: f64) -> ScrewSwept<f64> { beside(&sq(5e-3, P, P), 2.0 * P, turns).unwrap() }
fn vol(b: &topo::AtRestBody<f64>) -> Result<(f64, f64, f64), String> {
    let m = topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())).map_err(|e| format!("{e}"))?;
    let m = m.met().map_err(|_| "not met")?.enclosure();
    Ok((m.volume_lo, m.volume_hi, m.surface_area))
}
fn stray(s: &ScrewSwept<f64>) -> f64 {
    s.walls.iter().flatten().flatten().map(|&f| { let a = s.body.face_surface(f).unwrap().approx().unwrap(); certify_screw(a.description(), a.fit(), a.window(), tol()).unwrap().hull_sup }).fold(0.0, f64::max)
}
fn v3(v: Vec3<f64>) -> String { format!("[{:e},{:e},{:e}]", v.x, v.y, v.z) }
fn vp(v: Point3<f64>) -> String { format!("[{:e},{:e},{:e}]", v.x, v.y, v.z) }

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mode = a.first().map(String::as_str).unwrap_or("");
    println!("eps {:e}", tol().eps());
    let num = |k: usize| a[k].parse::<f64>().unwrap();
    match mode {
        "cert" => cert(a[1].parse().unwrap(), a[2].parse().unwrap(), &a[3]),
        "near" => near(),
        "vols" => vols(a[1].parse().unwrap(), a[2].parse().unwrap()),
        "verbs" => verbs(num(1)),
        "time" => time(num(1)),
        "corner" => corner(),
        "far" => far(),
        "moved" => moved(),
        "wrap" => wrap(),
        "slot" => slot(),
        "tall" => tall(),
        "skew" => skew(&a[1]),
        "programs" => programs(),
        "cross" => cross(),
        "clear" => clear(),
        "grow" => grow(num(1)),
        "tall1" => { let n = num(1); let c = 1e-3; let t = Instant::now(); let (b, g) = general_routes_of(|| beside(&[(1.0, 0.0, 0.), (1.001, 0.0, 0.), (1.001 + 0.004 * n, n * c, 0.), (1.0 + 0.004 * n, n * c, 0.)], c, 0.01)); println!("{n} climbs: {} [{:.1}s] {g:?}", b.is_ok(), t.elapsed().as_secs_f64()); let b = b.unwrap(); let t = Instant::now(); topo::validate_geometric(&b.body, tol()).unwrap(); println!("tier 3 {:.1}s", t.elapsed().as_secs_f64()); }
        "wide" => wide(),
        _ => panic!("mode"),
    }
}

/// Random walls, dumped whole for an oracle in 50 digits.
fn cert(seed: u64, count: usize, out: &str) {
    use std::fmt::Write;
    let mut g = Rng(seed * 0x9E37_79B9_7F4A_7C15 | 1);
    let mut s = String::new();
    let (mut ok, mut no) = (0, 0);
    for k in 0..count {
        let far = [0.0, 1.0, 100.0][k % 3];
        let o = Point3::new(g.r(-1., 1.) * far, g.r(-1., 1.) * far, g.r(-1., 1.) * far);
        let ax = g.dir(); let ou = g.dir();
        let frame = Frame::new(o, ax, ou);
        let r = g.lr(1e-3, 0.3);
        let climb = g.lr(3e-2, 100.0) * r * if g.n() < 0.5 { -1.0 } else { 1.0 };
        let turns = [0.03, 0.7, 1.0, 5.0, 17.3][(k / 3) % 5];
        let rise = climb.abs() * turns;
        let kind = k % 5;
        let near = 10f64.powf(g.r(-9.0, -3.0));
        let at = |x: f64, y: f64, z: f64| frame.at_local((x, y, z));
        let line = |a: Point3<f64>, b: Point3<f64>| { let d = b - a; (Curve3::line(a, UnitVec3::squared(d)), (0.0, long(d))) };
        let h = climb.abs();
        let mut conic: Option<(Frame<f64>, f64)> = None;
        let (name, (curve, span)) = match kind {
            0 => ("slant", line(at(r, 0.1 * r, 0.0), at(r * g.r(0.2, 1.0), 0.1 * r, h * g.r(-0.9, 0.9)))),
            1 => ("steep", line(at(r, 0.0, 0.0), at(r * 0.3, 0.0, h * 1e-4))),
            2 => ("near-axis", line(at(near, 0.0, 0.0), at(r, 0.0, h * g.r(-0.5, 0.5)))),
            3 => { let f = Frame::new(at(r, 0.0, 0.0), frame.v_ref(), frame.u_ref()); let q = g.r(0.05, 0.9) * r.min(h * 0.45); conic = Some((f, q)); ("arc", (Curve3::circle(f.origin(), f.axis(), geom_core::Size::fixture(q), f.u_ref()), (g.r(-3., 0.), g.r(0.5, 3.)))) }
            _ => { let f = Frame::new(at(0.4 * r, 0.0, 0.0), frame.axis(), frame.u_ref()); conic = Some((f, r)); ("disc", (Curve3::circle(f.origin(), f.axis(), geom_core::Size::fixture(r), f.u_ref()), (g.r(-3., 0.), g.r(0.5, 3.)))) }
        };
        let sw = SweptByScrew { screw: Screw { frame, climb }, curve, span, rise };
        let res = (|| { let f = fit_section(&sw, tol())?; let n = turn_spans(&sw.screw, rise, f.reach(), tol())?; let w = wall(&sw, &f, n)?; let c = certify_screw(&w.description, &w.fit, w.window, tol())?; Ok::<_, geom_brep::ScrewFitError>((w, c)) })();
        match res {
            Err(e) => { no += 1; println!("{k} {name} r={r:.2e} climb={climb:.2e} turns={turns} far={far}: {e}"); }
            Ok((w, c)) => {
                ok += 1;
                if w.fit.control().len() > 150_000 { continue; }
                let cu = match &sw.curve { Curve3::Line(l) => format!("{{\"k\":\"line\",\"o\":{},\"d\":{}}}", vp(l.origin), v3(l.dir.get())), Curve3::Circle(_) => { let (f, q) = conic.unwrap(); format!("{{\"k\":\"circle\",\"o\":{},\"w\":{},\"u\":{},\"r\":{:e}}}", vp(f.origin()), v3(f.axis()), v3(f.u_ref()), q) } _ => unreachable!() };
                let (nu, nv) = w.fit.control_counts();
                write!(s, "{{\"name\":\"{name}\",\"case\":{k},\"o\":{},\"w\":{},\"u\":{},\"v\":{},\"climb\":{:e},\"rise\":{:e},\"span\":[{:e},{:e}],\"curve\":{cu},\"nu\":{nu},\"nv\":{nv},\"ku\":{:?},\"kv\":{:?},\"cert\":[{:e},{:e},{:e},{:e}],\"net\":[", vp(frame.origin()), v3(frame.axis()), v3(frame.u_ref()), v3(frame.v_ref()), climb, rise, span.0, span.1, w.fit.knot_values_u().values(), w.fit.knot_values_v().values(), c.section_sup, c.turn_sup, c.net_sup, c.hull_sup).unwrap();
                for (i, p) in w.fit.control().iter().enumerate() { if i > 0 { s.push(','); } s.push_str(&vp(*p)); }
                s.push_str("]}\n");
            }
        }
    }
    println!("certified {ok}, refused {no}");
    std::fs::write(out, s).unwrap();
}

/// Turns that nearly touch: a tall blade beside its axis at a steep climb.
fn near() {
    let eps = tol().eps();
    for (r, climb) in [(5e-3, 2e-3), (2e-3, 0.1), (1e-3, 1.0), (5e-4, 1.0)] {
        for gap in [0.5, 5.0, 11.0, 20.0, 100.0, 1000.0] {
            let g = gap * eps;
            let flat = g * std::f64::consts::TAU * r / climb;
            let t = Instant::now();
            let b = beside(&sq(r, 0.5 * r, climb - g), climb, if climb > 0.5 { 0.05 } else { 0.4 });
            let said = match &b {
                Err(e) => format!("refused: {}", &e[..e.len().min(170)]),
                Ok(b) => {
                    let mut least = f64::INFINITY;
                    let vs: Vec<_> = b.body.vertex_points().map(|(_, p)| p).collect();
                    for i in 0..vs.len() { for j in 0..i { least = least.min(long(vs[i] - vs[j])); } }
                    let c = topo::validate_pseudomanifold(&b.body, &topo::boolean::ContactRecords::default(), tol());
                    format!("SERVED; least vertex gap {least:.2e} ({:.3} eps); census {}", least / eps, match c { Ok(()) => "clean".to_string(), Err(e) => format!("{} findings, first {:.200}", e.len(), format!("{:?}", e[0])) })
                }
            };
            println!("r {r:e} climb {climb:e} gap {gap} eps, flat gap {:.3} eps: {said} [{:.1}s]", flat / eps, t.elapsed().as_secs_f64());
        }
    }
}

/// Random polygons with bulges beside the axis: Pappus against the measure.
fn vols(seed: u64, count: usize) {
    let mut g = Rng(seed * 0x9E37_79B9_7F4A_7C15 | 1);
    let (mut ok, mut no, mut bad) = (0, 0, 0);
    for k in 0..count {
        let n = 3 + (g.n() * 5.0) as usize;
        let (r, size) = (g.lr(2e-3, 5e-2), g.r(0.1, 0.9));
        let s = r * size;
        let mut at = vec![];
        for i in 0..n { let t = std::f64::consts::TAU * (i as f64 + g.r(0.0, 0.6)) / n as f64; let q = s * g.r(0.4, 1.0); at.push((r + q * t.cos(), q * t.sin(), if g.n() < 0.4 { g.r(-0.3, 0.5) } else { 0.0 })); }
        // area and first moment, exactly, chord polygon and circular segments
        let (mut a, mut m) = (0.0, 0.0);
        for i in 0..n {
            let (p, q) = (at[i], at[(i + 1) % n]);
            let c = p.0 * q.1 - q.0 * p.1; a += c / 2.0; m += c * (p.0 + q.0) / 6.0;
            if p.2 != 0.0 {
                let (dx, dy) = (q.0 - p.0, q.1 - p.1); let l = (dx * dx + dy * dy).sqrt(); let b: f64 = p.2;
                let rad = l * (1.0 + b * b) / (4.0 * b.abs()); let th = 4.0 * b.atan();
                let (nx, _ny) = (-dy / l, dx / l); let cx = (p.0 + q.0) / 2.0 + nx * l * (1.0 - b * b) / (4.0 * b);
                let seg = rad * rad * (th - th.sin()) / 2.0;
                let off = 4.0 * rad * (th.abs() / 2.0).sin().powi(3) / (3.0 * (th.abs() - th.abs().sin()));
                a += seg; m += seg * (cx - nx * b.signum() * off);
            }
        }
        let climb = g.r(1.05, 6.0) * 2.0 * s * 1.3 * if g.n() < 0.5 { -1.0 } else { 1.0 };
        let turns = [0.02, 0.35, 1.0, 2.0, 4.6][k % 5];
        let (built, gen_) = general_routes_of(|| beside(&at, climb, turns));
        match built {
            Err(e) => { no += 1; println!("{k}: n {n} climb {climb:.2e} turns {turns}: {:.260}", e) }
            Ok(b) => {
                let want = std::f64::consts::TAU * m * turns;
                let (lo, hi, area) = vol(&b.body).unwrap();
                let by = stray(&b) * area * 1.001 + 4e-14 * want;
                let e = if want < lo - by { want - lo } else if want > hi + by { want - hi } else { 0.0 };
                if e != 0.0 || !gen_.is_empty() { bad += 1; println!("BAD {k}: want {want:e} in [{lo:e},{hi:e}] ± {by:e}: off {e:e} {gen_:?}"); }
                ok += 1;
            }
        }
    }
    println!("volumes: {ok} built, {no} refused, {bad} bad");
}

fn report<T>(what: &str, t: Instant, gen_: &[&str], r: Result<T, String>) -> Option<T> {
    let s = t.elapsed().as_secs_f64();
    let mut g: Vec<&str> = gen_.to_vec(); g.sort(); let n = g.len(); g.dedup();
    match r { Ok(x) => { println!("{what}: ok [{s:.2}s] general {n} {g:?}"); Some(x) } Err(e) => { println!("{what}: refused [{s:.2}s] general {n} {g:?}: {:.330}", e.replace('\n', " ")); None } }
}
fn run<T>(what: &str, f: impl FnOnce() -> Result<T, String>) -> Option<T> {
    let t = Instant::now();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| general_routes_of(f)));
    match r { Ok((r, g)) => report(what, t, &g, r), Err(_) => { println!("{what}: PANIC [{:.2}s]", t.elapsed().as_secs_f64()); None } }
}

fn verbs(turns: f64) {
    let e = |x: &dyn std::fmt::Display| format!("{x}");
    for (name, b, len) in [("rod", rod(turns).unwrap(), turns * P), ("spring", spring(turns), turns * 2.0 * P)] {
        println!("---- {name}, {turns} turns; volume {:?}", vol(&b.body).unwrap());
        let body = &b.body;
        for (what, n, o) in [("split square", Vec3::new(0., 0., 1.), Point3::new(0., 0., 0.437 * len)), ("split along the axis", Vec3::new(1., 0., 0.), Point3::new(1e-4, 0., 0.)), ("split aslant", Vec3::new(0.3, 0.2, 1.), Point3::new(0., 0., 0.5 * len)), ("split clear", Vec3::new(0., 0., 1.), Point3::new(0., 0., 2. * len)), ("split at the end", Vec3::new(0., 0., 1.), Point3::new(0., 0., len))] {
            let pl = topo::test_support::split_plane(o, n, tol());
            if let Some(r) = run(&format!("{name}: {what}"), || topo::splitting::split(body, &pl, tol()).map_err(|x| e(&x))) { println!("    {:.300}", format!("{:?}", r).replace('\n', " ")); }
        }
        let far = sweep::test_support::at_rest(&sweep::test_support::brick::<f64>((0.1, 0.11), (0.1, 0.11), (0.1, 0.11), tol()), tol());
        let through = sweep::test_support::at_rest(&sweep::test_support::brick::<f64>((-1e-3, 0.02), (-1e-3, 1e-3), (0.2 * len, 0.6 * len), tol()), tol());
        let around = sweep::test_support::at_rest(&sweep::test_support::brick::<f64>((-0.02, 0.02), (-0.02, 0.02), (-0.02, len + 0.02), tol()), tol());
        for (w, o) in [("far", &far), ("through", &through), ("around", &around)] {
            if let Some(r) = run(&format!("{name}: union {w}"), || topo::boolean::union(body, o, tol()).map_err(|x| e(&x))) { println!("    {:.160}", format!("{:?}", r)); }
            if let Some(r) = run(&format!("{name}: {w} less it"), || topo::boolean::subtract(o, body, tol()).map_err(|x| e(&x))) { println!("    {:.160}", format!("{:?}", r)); }
            if let Some(r) = run(&format!("{name}: intersect {w}"), || topo::boolean::intersect(body, o, tol()).map_err(|x| e(&x))) { println!("    {:.160}", format!("{:?}", r)); }
        }
        let seams: Vec<_> = b.seams[0][..1].to_vec();
        run(&format!("{name}: fillet a strut"), || sweep::fillet::fillet_edges(body, &seams, 5e-5, tol()).map_err(|x| e(&x)));
        let rims: Vec<_> = body.edges().map(|(k, _)| k).take(1).collect();
        run(&format!("{name}: fillet a rim"), || sweep::fillet::fillet_edges(body, &rims, 5e-5, tol()).map_err(|x| e(&x)));
        run(&format!("{name}: chamfer a strut"), || sweep::chamfer::chamfer_edges(body, &seams, 5e-5, tol()).map_err(|x| e(&x)));
        run(&format!("{name}: shell"), || topo::shell(body, 1e-4, tol(), geom_core::WorkAllowance::ONE).map_err(|x| e(&x)));
        run(&format!("{name}: shell open"), || topo::shell_open(body, 1e-4, &[b.top], tol(), geom_core::WorkAllowance::ONE).map_err(|x| e(&x)));
        let file = run(&format!("{name}: step out"), || step_export::step_string(body, &step_export::StepOptions::default(), tol()).map_err(|x| e(&x)));
        if let Some(f) = file {
            println!("    {} bytes", f.len());
            if let Some(i) = run(&format!("{name}: step in"), || step_import::import_step(&f, &step_import::ImportOptions::default(), tol()).map_err(|x| e(&x))) { println!("    {:.300}", format!("{:?}", i).replace('\n', " ")); }
        }
        run(&format!("{name}: census"), || topo::validate_pseudomanifold(body, &topo::boolean::ContactRecords::default(), tol()).map_err(|x| format!("{:.300}", format!("{x:?}"))));
        for q in [Point3::new(1e-5, 0., 0.5 * len), Point3::new(5e-3, 0., 0.5 * len), Point3::new(0.05, 0., 0.)] {
            if let Some(r) = run(&format!("{name}: point {q:?}"), || topo::point_in_solid(body, q, Band::linear(tol()).unwrap(), tol()).map_err(|x| e(&x))) { println!("    {r:?}"); }
        }
    }
}

fn time(turns: f64) {
    for name in ["rod", "spring"] {
        let t = Instant::now();
        let b = if name == "rod" { rod(turns).unwrap() } else { spring(turns) };
        print!("{name} {turns}: build+finish {:.2}s", t.elapsed().as_secs_f64());
        let t = Instant::now(); topo::validate_geometric(&b.body, tol()).unwrap(); print!(", tier3 {:.2}", t.elapsed().as_secs_f64());
        let t = Instant::now(); let v = vol(&b.body).unwrap(); print!(", mass {:.2}", t.elapsed().as_secs_f64());
        let t = Instant::now(); let m = mesh::tessellate(&b.body, 1e-5, tol()).unwrap(); print!(", mesh {:.2}", t.elapsed().as_secs_f64());
        let t = Instant::now(); let f = step_export::step_string(&b.body, &step_export::StepOptions::default(), tol()); print!(", step {:.2}", t.elapsed().as_secs_f64());
        let iso = Isometry::Proper(RigidMotion::rotation(UnitVec3::exact_x(), 0.7).unwrap());
        let t = Instant::now(); let mv = b.body.moved_by(&iso, tol()); print!(", move {:.2}{}", t.elapsed().as_secs_f64(), if mv.is_ok() { "" } else { " REFUSED" });
        let mi = Isometry::Improper(Reflection::across_unit(Point3::new(0.1, 0., 0.), UnitVec3::exact_x()));
        let t = Instant::now(); let mr = b.body.moved_by(&mi, tol()); println!(", mirror {:.2}{}; volume {:e} ± {:.1e}", t.elapsed().as_secs_f64(), if mr.is_ok() { "" } else { " REFUSED" }, 0.5 * (v.0 + v.1), 0.5 * (v.1 - v.0));
        let _ = (m, f);
    }
}

/// Corners that turn back on themselves, and outlines on either side.
fn corner() {
    // a horn: two arcs that leave a corner along one line
    let r = 6e-3;
    for (what, at) in [
        ("cusp horn", vec![(r, -1e-3, 0.414_213_562_373_095), (r + 1e-3, 0.0, 0.0), (r, 0.0, -0.0)]),
        ("lune", vec![(r, -1e-3, 0.5), (r, 1e-3, -0.4)]),
        ("thin lune", vec![(r, -1e-3, 0.5), (r, 1e-3, -0.499_99)]),
        ("needle", vec![(r, 0.0, 0.0), (r + 1e-3, 1e-7, 0.0), (r + 1e-3, 1e-6, 0.0)]),
        ("inner tangent horn", vec![(r, 0.0, 1.0), (r + 2e-3, 0.0, 1.0)]),
    ] {
        for c in [3e-3, -3e-3] { match beside(&at, c, 0.6) { Ok(b) => println!("{what} {c}: served {:?} stray {:.1e}", vol(&b.body), stray(&b)), Err(e) => println!("{what} {c}: {e:.300}") } }
    }
    for (what, at, side) in [("rises", [(R, 0.0), (0.8 * R, 0.5 * P), (R, P)], 1.0), ("falls", [(R, P), (0.8 * R, 0.5 * P), (R, 0.0)], 1.0), ("rises left", [(-R, 0.0), (-0.8 * R, 0.5 * P), (-R, P)], -1.0), ("falls left", [(-R, P), (-0.8 * R, 0.5 * P), (-R, 0.0)], -1.0)] {
        for c in [P, -P] {
            let o = outline(&at);
            let q = 0.8 * R; let want = std::f64::consts::PI * P * (R * R + R * q + q * q) / 3.0;
            match screw_sweep(ScrewSection::Around { outline: &o, plane: SketchPlane::zx(), axis: axis(0.0) }, c, 1.0, tol()) { Ok(b) => { let v = vol(&b.body).unwrap(); println!("{what} {c}: {:.3e} rel off", (0.5 * (v.0 + v.1) - want) / want) } Err(e) => println!("{what} {c}: {e}") }
        }
    }
}

/// Axes far from the origin.
fn far() {
    for d in [0.0, 1.0, 1e2, 1e3, 1e4, 1e5, 1e6] {
        let plane = sweep::test_support::sketch_from_axes(Point3::new(d, 0.3 * d, -0.7 * d), Vec3::new(2., 1., -2.), Vec3::new(1., 2., 2.), tol());
        let pr = bulged(&sq(5e-3, P, P), plane).unwrap();
        match screw_sweep(ScrewSection::Beside { profile: &pr, axis: axis(0.0) }, 2.0 * P, 1.0, tol()) { Ok(b) => println!("{d:e}: built, stray {:.2e}, volume {:?}", stray(&b), vol(&b.body)), Err(e) => println!("{d:e}: {e}") }
    }
}

/// A moved and a mirrored wall's description against its fit, point by point.
fn moved() {
    let b = rod(1.3).unwrap(); let sp = spring(0.7);
    for (n, b) in [("rod", &b), ("spring", &sp)] {
        for (what, iso) in [
            ("turn", Isometry::Proper(RigidMotion::rotation(UnitVec3::exact_x(), 0.7).unwrap())),
            ("mirror x", Isometry::Improper(Reflection::across(Point3::new(0.01, 0., 0.), Vec3::new(1., 0.4, 0.3), tol()).unwrap())),
            ("mirror along", Isometry::Improper(Reflection::across_unit(Point3::new(0.0, 0., 0.01), UnitVec3::exact_z()))),
        ] {
            match b.body.moved_by(&iso, tol()) {
                Err(e) => println!("{n} {what}: {e}"),
                Ok(m) => {
                    let mut worst: f64 = 0.0; let mut climbs = vec![];
                    for (f, _) in m.faces() { let s = m.face_surface(f).unwrap(); let Some(a) = s.approx() else { continue }; let d = a.screw().unwrap(); climbs.push(d.screw.climb);
                        let (_, v1) = a.window().v;
                        for i in 0..=20 { for j in 0..=20 { let (u, v) = (i as f64 / 20., j as f64 / 20.); worst = worst.max(long(a.fit().eval(u, v * v1) - d.at(u, v * d.rise))); } } }
                    climbs.dedup();
                    let c = topo::validate_geometric(&m, tol()).map_err(|e| format!("{e:?}"));
                    println!("{n} {what}: fit off description {worst:.2e}, climb {climbs:?}, tier 3 {c:?}, volume {:?} from {:?}", vol(&m), vol(&b.body));
                }
            }
        }
    }
}

fn describe(b: &Result<ScrewSwept<f64>, String>) -> String {
    match b {
        Err(e) => format!("refused: {}", &e[..e.len().min(230)]),
        Ok(b) => {
            let vs: Vec<_> = b.body.vertex_points().map(|(_, p)| p).collect();
            let mut least = f64::INFINITY;
            for i in 0..vs.len() { for j in 0..i { least = least.min(long(vs[i] - vs[j])); } }
            let c = topo::validate_pseudomanifold(&b.body, &topo::boolean::ContactRecords::default(), tol());
            let t = topo::validate_geometric(&b.body, tol());
            // The least distance between two walls that share no edge, over rows at one height.
            let ws: Vec<_> = b.walls[0].iter().flatten().map(|&f| b.body.face_surface(f).unwrap().approx().unwrap().clone()).collect();
            format!("SERVED; least vertex gap {least:.3e} = {:.4} eps; tier 3 {}; stray {:.1e}; census {}; volume {:?}", least / tol().eps(), t.is_ok(), stray(b), match c { Ok(()) => "clean".to_string(), Err(e) => format!("{} findings, first {:.160}", e.len(), format!("{:?}", e[0])) }, vol(&b.body).map(|v| (v.0, v.1)))
        }
    }
}
/// The blade of `near` with a corner halfway up each side, so that no straight
/// chain edge runs between the two corners that nearly meet a turn on.
fn wrap() {
    let eps = tol().eps();
    for (r, climb) in [(2e-3, 0.1), (1e-3, 1.0), (1e-2, 1.0)] {
        for gap in [11.0, 20.0, 100.0, 1000.0] {
            let h = 0.5 * (climb - gap * eps); let w = 0.25 * r;
            let at = [(r - w, -h, 0.), (r + w, -h, 0.), (r + 1.2 * w, 0.0, 0.), (r + w, h, 0.), (r - w, h, 0.), (r - 1.2 * w, 0.0, 0.)];
            for turns in [0.05, 1.0] {
            let b = beside(&at, climb, turns);
            println!("r {r:e} climb {climb:e} gap along the axis {gap} eps, turns {turns}, true gap {:.4} eps: {}", gap * std::f64::consts::TAU * r / climb / (1.0f64 + (std::f64::consts::TAU * r / climb).powi(2)).sqrt(), describe(&b));
            }
        }
    }
}
/// A bar across its axis with a narrow slot, twisted with a small climb: the slot's two
/// sides are walls that lie nearly flat, and nearer each other than the slot is wide.
fn slot() {
    let eps = tol().eps();
    for (big, w, climb) in [(5e-2, 50.0 * eps, 1e-3), (5e-2, 11.0 * eps, 1e-3), (5e-2, 1000.0 * eps, 1e-3), (5e-3, 100.0 * eps, 1e-3)] {
        let at = [(-big, -big, 0.), (big, -big, 0.), (big, -0.5 * w, 0.), (0.3 * big, -0.5 * w, 0.), (0.3 * big, 0.5 * w, 0.), (big, 0.5 * w, 0.), (big, big, 0.), (-big, big, 0.)];
        for turns in [0.3, 2.0] {
        let b = bulged(&at, SketchPlane::xy()).and_then(|pr| screw_sweep(ScrewSection::Across { profile: &pr, at: p2(0., 0.) }, climb, turns, tol()).map_err(|e| format!("{e}")));
        println!("bar {big:e}, slot {:.0} eps, climb {climb:e}, turns {turns}; walls {:.3} eps apart at the corner: {}", w / eps, w / eps * climb / (std::f64::consts::TAU * big), describe(&b));
        }
    }
}
/// A thin section taller than 512 climbs that never meets itself.
fn tall() {
    for n in [100.0, 500.0, 520.0, 650.0] {
        let c = 1e-3;
        let at = [(1.0, 0.0, 0.), (1.001, 0.0, 0.), (1.001 + 0.004 * n, n * c, 0.), (1.0 + 0.004 * n, n * c, 0.)];
        let t = Instant::now();
        let b = beside(&at, c, 0.01);
        println!("section {n} climbs tall: {} [{:.1}s]", match &b { Ok(_) => "served".into(), Err(e) => e.clone() }, t.elapsed().as_secs_f64());
    }
}
/// A thin wire's worth of radius over a long rise, about an axis whose frame is
/// square only to rounding.
fn skew(out: &str) {
    use std::fmt::Write;
    let mut g = Rng(77); let mut s = String::new();
    for k in 0..200 {
        let frame = Frame::new(Point3::new(0., 0., 0.), g.dir(), g.dir());
        let r = 1e-7; let rise = 900.0; let climb = 900.0 * 4.0;
        let a = frame.at_local((r, 0., 0.)); let b = frame.at_local((0.5 * r, 0.1 * r, 0.)); let d = b - a;
        let sw = SweptByScrew { screw: Screw { frame, climb }, curve: Curve3::line(a, UnitVec3::squared(d)), span: (0.0, long(d)), rise };
        let f = fit_section(&sw, tol()).unwrap(); let n = turn_spans(&sw.screw, rise, f.reach(), tol()).unwrap(); let w = wall(&sw, &f, n).unwrap();
        let c = match certify_screw(&w.description, &w.fit, w.window, tol()) { Ok(c) => c, Err(e) => { println!("{e}"); continue } };
        let Curve3::Line(l) = &sw.curve else { unreachable!() };
        let (nu, nv) = w.fit.control_counts();
        write!(s, "{{\"name\":\"skew\",\"case\":{k},\"o\":{},\"w\":{},\"u\":{},\"v\":{},\"climb\":{:e},\"rise\":{:e},\"span\":[{:e},{:e}],\"curve\":{{\"k\":\"line\",\"o\":{},\"d\":{}}},\"nu\":{nu},\"nv\":{nv},\"ku\":{:?},\"kv\":{:?},\"cert\":[{:e},{:e},{:e},{:e}],\"net\":[", vp(frame.origin()), v3(frame.axis()), v3(frame.u_ref()), v3(frame.v_ref()), climb, rise, sw.span.0, sw.span.1, vp(l.origin), v3(l.dir.get()), w.fit.knot_values_u().values(), w.fit.knot_values_v().values(), c.section_sup, c.turn_sup, c.net_sup, c.hull_sup).unwrap();
        for (i, p) in w.fit.control().iter().enumerate() { if i > 0 { s.push(','); } s.push_str(&vp(*p)); }
        s.push_str("]}\n");
    }
    std::fs::write(out, s).unwrap();
}
/// What an author writes: a tap, a die and a spring.
fn programs() {
    // A tap: a rod taken from a block.
    let block = sweep::test_support::at_rest(&sweep::test_support::brick::<f64>((-5e-3, 5e-3), (-5e-3, 5e-3), (2e-3, 6e-3), tol()), tol());
    let tool = rod(8.0).unwrap();
    run("tap: block less the rod", || topo::boolean::subtract(&block, &tool.body, tol()).map_err(|x| format!("{x}")));
    // A die: the thread's groove, a triangle beside the axis, taken from a shaft.
    let shaft = sweep::test_support::at_rest(&sweep::test_support::prism::<f64>(sweep::test_support::corners(&[(-4e-3, -4e-3), (4e-3, -4e-3), (4e-3, 4e-3), (-4e-3, 4e-3)]), 6e-3, tol()), tol());
    let groove = beside(&[(2.6e-3, -0.1e-3, 0.), (3.4e-3, -0.4e-3, 0.), (3.4e-3, 0.4e-3, 0.), (2.6e-3, 0.1e-3, 0.)], P, 5.0).unwrap();
    run("die: shaft less the groove", || topo::boolean::subtract(&shaft, &groove.body, tol()).map_err(|x| format!("{x}")));
    // A groove whose turns meet at the crest, as a cutter's do.
    match beside(&[(2.6e-3, 0.0, 0.), (3.4e-3, -0.5e-3, 0.), (3.4e-3, 0.5e-3, 0.)], P, 5.0) { Ok(_) => println!("full groove: served"), Err(e) => println!("full groove: {e}") }
    // A spring of round wire.
    let wire = ConstructedProfile::new(SketchPlane::zx(), vec![profile::circle(p2(5e-3, 0.0), 0.5e-3, tol()).unwrap().loop_]).validate(tol()).unwrap();
    let s = screw_sweep(ScrewSection::Beside { profile: &wire, axis: axis(0.0) }, 2.0 * P, 6.0, tol()).unwrap();
    println!("spring: volume {:?}, exact {:e}", vol(&s.body).unwrap(), std::f64::consts::PI * 0.25e-6 * std::f64::consts::TAU * 5e-3 * 6.0);
}

/// Two slanted sides that nearly meet a turn on, at a steep climb: the stored rims of
/// the two walls, read at one radius, and which side of each other they stand.
fn cross() {
    let eps = tol().eps();
    let mut g = Rng(12345);
    let mut best: Option<(f64, Vec<(f64, f64, f64)>, f64)> = None;
    for _ in 0..4000 {
        let climb = g.lr(0.02, 2.0); let r = g.lr(2e-4, 5e-3); let w = g.r(0.1, 0.5) * r; let sl = g.r(0.05, 0.6) * climb;
        let gap = 21.0 * eps; let k = sl / (2.0 * w); let long_ = g.r(1.2, 1.9);
        // bottom, up the outside, back along the top, whose slope is the bottom's, and down the inside.
        let at = vec![(r - w, 0.0, 0.), (r + w, sl, 0.), (r + (2.0 * long_ - 1.0) * w + 0.1 * w, 0.6 * climb + sl, 0.), (r + (2.0 * long_ - 1.0) * w, climb - gap + sl * long_, 0.), (r - w, climb - gap, 0.), (r - 1.2 * w, 0.5 * climb, 0.)];
        let plane_pt = |p: (f64, f64, f64)| Point3::new(p.0, 0.0, p.1);
        let frame = Frame::new(Point3::new(0., 0., 0.), Vec3::new(0., 0., 1.), Vec3::new(1., 0., 0.));
        let rise = 0.05 * climb;
        let side = |a: Point3<f64>, b: Point3<f64>| { let d = b - a; let sw = SweptByScrew { screw: Screw { frame, climb }, curve: Curve3::line(a, UnitVec3::squared(d)), span: (0.0, long(d)), rise }; let f = fit_section(&sw, tol()).ok()?; let n = turn_spans(&sw.screw, rise, f.reach(), tol()).ok()?; let w = wall(&sw, &f, n).ok()?; let c = certify_screw(&w.description, &w.fit, w.window, tol()).ok()?; Some((w.fit, c)) };
        let (Some((lo, cl)), Some((hi, ch))) = (side(plane_pt(at[0]), plane_pt(at[1])), side(plane_pt(at[4]), plane_pt(at[3]))) else { continue };
        let least = least_side(&lo, &hi, false);
        if best.as_ref().is_none_or(|b| least < b.0) { println!("least {least:.2e} m for a true {:.2e}, r {r:.2e} climb {climb:.2e} w {w:.2e} slant {sl:.2e}; certified {:.1e} and {:.1e}", gap * std::f64::consts::TAU * (r - w) / climb, cl.hull_sup, ch.hull_sup); best = Some((least, at, climb)); }
    }
    let (_, at, climb) = best.unwrap();
    println!("section {at:?}, climb {climb}");
    let b = beside(&at, climb, 0.05);
    println!("{}", describe(&b));
    if let Ok(b) = &b {
        let fit = |k: usize| { let f = b.walls[0][k][0]; (b.body.face_surface(f).unwrap().approx().unwrap().fit().clone()) };
        println!("on the served body: least signed separation of walls 0 and 3: {:.2e} m near end, {:.2e} m far end (their sides: opposite signs cross)", least_side(&fit(0), &fit(3), false), least_side(&fit(0), &fit(3), true));
        let (a, c) = signed(&fit(0), &fit(3), false); println!("signed separation runs from {a:.2e} to {c:.2e} m");
    }
}
fn rim(f: &geom::NurbsSurface<f64>, far: bool) -> Vec<(f64, f64)> { let v = if far { f.knot_values_v().domain().1 } else { 0.0 }; (0..=4000).map(|i| { let p = f.eval(i as f64 / 4000.0, v); ((p.x * p.x + p.y * p.y).sqrt(), p.y.atan2(p.x)) }).collect() }
/// The separation at a common radius, signed by the way round the axis: from least to most.
fn signed(lo: &geom::NurbsSurface<f64>, hi: &geom::NurbsSurface<f64>, far: bool) -> (f64, f64) {
    let v = if far { lo.knot_values_v().domain().1 } else { 0.0 };
    let at = |f: &geom::NurbsSurface<f64>, u: f64| { let p = f.eval(u, v); ((p.x * p.x + p.y * p.y).sqrt(), p.y.atan2(p.x)) };
    let up = at(hi, 1.0).0 > at(hi, 0.0).0;
    let (mut a, mut b) = (f64::INFINITY, f64::NEG_INFINITY);
    for i in 0..=600 {
        let (r, t) = at(lo, i as f64 / 600.0);
        let (mut l, mut h) = (0.0, 1.0);
        if (at(hi, 0.0).0.min(at(hi, 1.0).0)) > r || (at(hi, 0.0).0.max(at(hi, 1.0).0)) < r { continue; }
        for _ in 0..60 { let m = 0.5 * (l + h); if (at(hi, m).0 < r) == up { l = m } else { h = m } }
        let mut d = at(hi, 0.5 * (l + h)).1 - t; let tau = std::f64::consts::TAU; d -= tau * (d / tau).round();
        a = a.min(d * r); b = b.max(d * r);
    }
    (a, b)
}
fn least_side(lo: &geom::NurbsSurface<f64>, hi: &geom::NurbsSurface<f64>, far: bool) -> f64 {
    let (a, b) = signed(lo, hi, far);
    // Positive where they keep to one side of each other; negative by how far they cross.
    if a > 0.0 || b < 0.0 { a.abs().min(b.abs()) } else { -(a.abs().min(b.abs())) }
}

/// A plane, and a slab, well clear of a body: of a screw's, and of a loft's.
fn clear() {
    let r = rod(1.4).unwrap(); let l = sweep::test_support::at_rest(&sweep::test_support::loft_prism(tol()), tol());
    for (n, b) in [("rod", &r.body), ("loft", &l)] {
        let top = b.vertex_points().map(|(_, p)| p.z).fold(0.0, f64::max);
        for k in [1.01, 2.0, 10.0, 1000.0] { let pl = topo::test_support::split_plane(Point3::new(0., 0., k * top), Vec3::new(0., 0., 1.), tol()); run(&format!("{n}: split at {k} of its height"), || topo::splitting::split(b, &pl, tol()).map_err(|x| format!("{x}"))); }
    }
}
/// The stages that the pull request does not time.
fn grow(turns: f64) {
    for (n, b) in [("rod", rod(turns).unwrap()), ("spring", spring(turns))] {
        for d in [1e-4, 1e-5] { let t = Instant::now(); let m = mesh::tessellate(&b.body, d, tol()).unwrap(); println!("{n} {turns}: mesh at {d:e}, {} triangles, {:.2}s", m.patches.iter().map(|p| p.triangles.len()).sum::<usize>(), t.elapsed().as_secs_f64()); }
        run(&format!("{n} {turns}: census"), || topo::validate_pseudomanifold(&b.body, &topo::boolean::ContactRecords::default(), tol()).map_err(|x| format!("{:.200}", format!("{x:?}"))));
        run(&format!("{n} {turns}: point in solid"), || topo::point_in_solid(&b.body, Point3::new(1e-5, 2e-5, 0.4e-3 * turns), Band::linear(tol()).unwrap(), tol()).map_err(|x| format!("{x}")));
        let far = sweep::test_support::at_rest(&sweep::test_support::brick::<f64>((-0.02, 0.02), (-0.02, 0.02), (-0.02, 0.4), tol()), tol());
        run(&format!("{n} {turns}: cavity"), || topo::boolean::subtract(&far, &b.body, tol()).map_err(|x| format!("{x}")));
        if turns <= 4.0 { let f = step_export::step_string(&b.body, &step_export::StepOptions::default(), tol()).unwrap(); run(&format!("{n} {turns}: step in"), || step_import::import_step(&f, &step_import::ImportOptions::default(), tol()).map_err(|x| format!("{x}"))); }
    }
}
/// A climb that is an interval with width: the volume must hold every member's.
fn wide() {
    for w in [0.0, 1e-14, 1e-12, 1e-11, 1e-10, 1e-8] {
        let p = |x: f64, y: f64| Point2::new(Interval::from_bounds(x, x), Interval::from_bounds(y, y));
        let path = Open.at(p(4.5e-3, -0.5e-3)).line_to(p(5.5e-3, -0.5e-3), tol()).unwrap().line_to(p(5.5e-3, 0.5e-3), tol()).unwrap().line_to(p(4.5e-3, 0.5e-3), tol()).unwrap();
        let pr = ConstructedProfile::new(SketchPlane::zx(), vec![path.line_to(Start, tol()).unwrap().into()]).validate(tol()).unwrap();
        let ax = RevolveAxis { origin: p(0., 0.), dir: Vec2::new(Interval::from_bounds(0., 0.), Interval::from_bounds(1., 1.)) };
        let r = screw_sweep(ScrewSection::Beside { profile: &pr, axis: ax }, Interval::from_bounds(2e-3, 2e-3 + w), Interval::from_bounds(1., 1.), tol());
        println!("climb 2 mm + [0, {w:e}]: {}", match r { Ok(_) => "built".to_string(), Err(e) => format!("{e:.300}") });
    }
}
