//! Review probe: screw bodies, through the doors.
#![allow(clippy::all, clippy::pedantic, clippy::print_stdout, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom::surfaces::screw::general_routes_of;
use geom_core::{Point2, Point3, Tol, UnitVec3, Vec2, Vec3};
use profile::{ConstructedProfile, Open, PlanarChain, SketchPlane, Start, ValidatedProfile};
use std::time::Instant;
use sweep::{RevolveAxis, ScrewSection, ScrewSweepError, ScrewSwept, screw_sweep};
use topo::FinishedBody;
const P: f64 = 1.0e-3;
const R: f64 = 3.0e-3;
const DEPTH: f64 = 0.541_265_877e-3;
fn tol() -> Tol { Tol::witness() }
fn axis(x: f64) -> RevolveAxis<f64> { RevolveAxis { origin: Point2::new(x, 0.0), dir: Vec2::new(0.0, 1.0) } }
fn poly(at: &[(f64, f64)], plane: SketchPlane<f64>) -> Result<ValidatedProfile<f64>, String> {
    let p = |i: usize| Point2::new(at[i].0, at[i].1);
    let mut path = Open.at(p(0)).line_to(p(1), tol()).map_err(|e| format!("{e:?}"))?;
    for i in 2..at.len() { path = path.line_to(p(i), tol()).map_err(|e| format!("{e:?}"))?; }
    ConstructedProfile::new(plane, vec![path.line_to(Start, tol()).map_err(|e| format!("{e:?}"))?.into()]).validate(tol()).map_err(|e| format!("{e:?}"))
}
fn chain(at: &[(f64, f64)]) -> PlanarChain<f64> {
    let p = |i: usize| Point2::new(at[i].0, at[i].1);
    let mut path = Open.at(p(0)).line_to(p(1), tol()).unwrap();
    for i in 2..at.len() { path = path.line_to(p(i), tol()).unwrap(); }
    path.end(tol()).unwrap().chain
}
fn rod(turns: f64, climb: f64) -> Result<ScrewSwept<f64>, ScrewSweepError> {
    let l = R - DEPTH;
    let c = chain(&[(R, 0.0), (R, 0.125 * P), (l, 0.4375 * P), (l, 0.6875 * P), (R, P)]);
    screw_sweep(ScrewSection::Around { outline: &c, plane: SketchPlane::zx(), axis: axis(0.0) }, climb, turns, tol())
}
fn spring(turns: f64, r: f64, (w, h): (f64, f64), climb: f64) -> Result<ScrewSwept<f64>, ScrewSweepError> {
    let b = poly(&[(r - w / 2., -h / 2.), (r + w / 2., -h / 2.), (r + w / 2., h / 2.), (r - w / 2., h / 2.)], SketchPlane::zx()).unwrap();
    screw_sweep(ScrewSection::Beside { profile: &b, axis: axis(0.0) }, climb, turns, tol())
}
fn bar(turns: f64) -> ScrewSwept<f64> {
    let a = 4e-3;
    let b = poly(&[(-a, -a), (a, -a), (a, a), (-a, a)], SketchPlane::xy()).unwrap();
    screw_sweep(ScrewSection::Across { profile: &b, at: Point2::new(1e-3, 0.5e-3) }, 0.08, turns, tol()).unwrap()
}
fn short(s: String) -> String { s.chars().take(420).collect() }
fn vol(b: &topo::AtRestBody<f64>) -> String {
    match topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())) { Err(e) => format!("REFUSED {e}"), Ok(m) => match m.met() { Ok(m) => { let e = m.enclosure(); format!("V [{:.12e}, {:.12e}] A {:.6e}", e.volume_lo, e.volume_hi, e.surface_area) } Err(_) => "wide".into() } }
}
fn census(b: &topo::AtRestBody<f64>) -> String {
    let t = Instant::now();
    let r = topo::validate_pseudomanifold(&**b, b.records(), tol());
    format!("census {} in {:.2}s", match r { Ok(()) => "clean".into(), Err(e) => short(format!("{} FINDINGS {:?}", e.len(), e[0])) }, t.elapsed().as_secs_f64())
}
fn walls(b: &topo::AtRestBody<f64>) -> String {
    let (mut n, mut bad, mut worst, mut hand) = (0, 0, 0.0f64, vec![]);
    for (k, _) in b.faces() { if let Some(a) = b.face_surface(k).ok().and_then(|s| s.approx()) { if let Some(s) = a.screw() { n += 1; hand.push(s.screw.climb.signum());
        match geom_brep::certify_screw(a.description(), a.fit(), a.window(), tol()) { Ok(c) => worst = worst.max(c.hull_sup), Err(e) => { bad += 1; println!("    wall does not certify: {e}"); } } } } }
    hand.dedup();
    format!("{n} screw walls, {bad} uncertified, worst {worst:.2e}, climb signs {hand:?}, {} faces", b.faces().count())
}
fn guard<Rr>(what: &str, f: impl FnOnce() -> Rr) -> Option<Rr> {
    let t = Instant::now();
    let (r, g) = general_routes_of(|| std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)));
    let mut u: std::collections::BTreeMap<&str, usize> = Default::default(); for s in g { *u.entry(s).or_default() += 1; }
    println!("  {what}: {:.2}s{}{}", t.elapsed().as_secs_f64(), if u.is_empty() { String::new() } else { format!(" GENERAL {u:?}") }, if r.is_err() { " PANICKED" } else { "" });
    r.ok()
}
/// Least distance in the end plane between the wall pieces of the outline one climb apart.
fn flat_gap(outline: &[(f64, f64)], climb: f64) -> f64 {
    let n = outline.len(); let m = 400; let mut pts = vec![];
    for i in 0..n { let (a, b) = (outline[i], outline[(i + 1) % n]); for k in 0..m { let f = k as f64 / m as f64; pts.push((a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)); } }
    let mut least = f64::INFINITY;
    let w = std::f64::consts::TAU / climb;
    for a in &pts { for b in &pts { // chord between flat points, one climb apart
        let th = w * (b.1 + climb.abs() - a.1); let q = (a.0 - b.0).powi(2) + 4.0 * a.0 * b.0 * (0.5 * th).sin().powi(2); if (b.1 + climb.abs() - a.1).abs() < climb.abs() / 2. { least = least.min(q.sqrt()); } } }
    least
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let num = |i: usize, d: f64| a.get(i).map_or(d, |x| x.parse().unwrap());
    println!("eps {:e}", tol().eps());
    match a[1].as_str() {
        "time" => for t in a[2..].iter().map(|x| x.parse::<f64>().unwrap()) {
            for (what, made) in [("rod", 0), ("spring", 1)] {
                let s = Instant::now();
                let r = guard(&format!("{what} {t} build"), || if made == 0 { rod(t, P) } else { spring(t, 5e-3, (P, P), 2e-3) }).unwrap();
                let _ = s; let r = match r { Ok(r) => r, Err(e) => { println!("  {e}"); continue } };
                guard("tier3", || topo::validate_geometric(&*r.body, tol()).is_ok());
                println!("  {}", guard("mass", || vol(&r.body)).unwrap());
                let m = guard("mesh 1e-4", || mesh::tessellate(&r.body, 1e-4, tol()).map(|m| m.patches.iter().map(|p| p.triangles.len()).sum::<usize>())); println!("    {m:?}");
                let f = guard("step", || step_export::step_string(&r.body, &Default::default(), tol()).map(|s| s.len())); println!("    {f:?}");
            }
        },
        "census" => { println!("rod {}", census(&rod(num(2, 1.0), P).unwrap().body)); println!("spring {}", census(&spring(num(2, 1.0), 5e-3, (P, P), 2e-3).unwrap().body)); println!("bar {}", census(&bar(0.25).body)); }
        "steep" => {
            let r = 1e-3; let climb = num(2, 1.0); let w = 0.2e-3; let turns = num(3, 0.05);
            for g in [3.0, 12.0, 20.0, 100.0, 1000.0, 1e4, 1e5] {
                let gap = g * tol().eps(); let h = climb - gap;
                let o = [(r - w / 2., -h / 2.), (r + w / 2., -h / 2.), (r + w / 2., h / 2.), (r - w / 2., h / 2.)];
                println!("climb {climb} gap along axis {gap:.2e} = {g} eps; gap in the flat end {:.3e} = {:.4} eps", flat_gap(&o, climb), flat_gap(&o, climb) / tol().eps());
                match guard("build", || spring(turns, r, (w, h), climb)) { Some(Ok(s)) => { println!("    SERVED {} {}", vol(&s.body), walls(&s.body)); println!("    {}", census(&s.body)); } Some(Err(e)) => println!("    {}", short(e.to_string())), None => {} }
            }
            // a thin wire: its height along the axis is well past the band
            for g in [20.0, 100.0, 1000.0, 1e4] { let h = g * tol().eps();
                println!("wire {h:.2e} high along the axis; {:.3} eps across", g * std::f64::consts::TAU * r / climb);
                match guard("build", || spring(turns, r, (w, h), climb)) { Some(Ok(s)) => { println!("    SERVED {} {}", vol(&s.body), walls(&s.body)); println!("    {}", census(&s.body)); } Some(Err(e)) => println!("    {}", short(e.to_string())), None => {} } }
        }
        "steep2" => {
            // the same wire with a corner half way up each upright side, so that no edge is short
            let r = num(4, 1e-3); let climb = num(2, 1.0); let w = 0.2 * r; let turns = num(3, 0.05);
            for g in [11.0, 20.0, 100.0, 300.0, 1000.0, 3000.0] {
                let h = climb - g * tol().eps();
                let o = [(r - w / 2., -h / 2.), (r + w / 2., -h / 2.), (r + 0.6 * w, 0.0), (r + w / 2., h / 2.), (r - w / 2., h / 2.), (r - 0.6 * w, 0.0)];
                let f = flat_gap(&o, climb);
                println!("climb {climb} radius {r}: gap along the axis {g} eps; between the walls in the flat end {f:.3e} m = {:.4} eps", f / tol().eps());
                let b = poly(&o, SketchPlane::zx()).unwrap();
                match guard("build", || screw_sweep(ScrewSection::Beside { profile: &b, axis: axis(0.0) }, climb, turns, tol())) { Some(Ok(s)) => { println!("    SERVED {} {}", vol(&s.body), walls(&s.body)); println!("    {}", census(&s.body)); println!("    tier3 {:?}", topo::validate_geometric(&*s.body, tol()).is_ok()); println!("    mesh {:?}", mesh::tessellate(&s.body, 1e-4, tol()).map(|m| m.positions.len()).map_err(|e| short(e.to_string())));
                    // how far the two facing walls stand, in the kernel's own stored walls
                    let (lo, hi) = (s.walls[0][0][0], s.walls[0][3][0]);
                    let near = |f| s.body.face_surface(f).unwrap().approx().unwrap().clone();
                    let (a, b) = (near(lo), near(hi)); let end = a.window().v.1; let mut m = f64::INFINITY; let mut sg = (0, 0);
                    for i in 0..=60 { for j in 0..=40 { let (u, v) = (i as f64 / 60., end * j as f64 / 40.); let p = a.fit().eval(u, v); let q = b.fit().eval(1.0 - u, v); let d = q - p; m = m.min(d.norm()); let n = a.fit().ders(u, v); if d.dot(n.du.cross(n.dv)) > 0. { sg.0 += 1 } else { sg.1 += 1 } } }
                    println!("    the two stored walls come within {m:.3e} m = {:.4} eps; side counts {sg:?}", m / tol().eps()); }
                    Some(Err(e)) => println!("    {}", short(e.to_string())), None => {} }
            }
        }
        "near" => {
            // the gap between turns of a shallow spring
            for g in [-5., -0.5, 0., 0.5, 2., 5., 9., 10.5, 12., 50.] { let h = 1e-3; let climb = h + g * tol().eps();
                for turns in [0.4, 1.0, 2.0] { print!("gap {g} eps turns {turns}: "); match spring(turns, 5e-3, (P, h), climb) { Ok(s) => println!("SERVED {}", if turns <= 1.0 { census(&s.body) } else { String::new() }), Err(e) => println!("{}", short(e.to_string())) } } }
            // crests that touch: a diamond whose tips meet one climb on
            for g in [-2., 0., 12., 1000.] { let h = 0.5e-3; let b = poly(&[(5e-3, -h), (5.5e-3, 0.), (5e-3, h), (4.5e-3, 0.)], SketchPlane::zx()).unwrap();
                print!("diamond tip gap {g} eps: "); match screw_sweep(ScrewSection::Beside { profile: &b, axis: axis(0.0) }, 2. * h + g * tol().eps(), 1.0, tol()) { Ok(s) => println!("SERVED {}", census(&s.body)), Err(e) => println!("{}", short(e.to_string())) } }
            for t in [1e-3, 1.0 - 1e-12, 1.0, 1.0 + 1e-12, 2.0, 3.0] { println!("rod turns {t}: {}", match rod(t, P) { Ok(s) => census(&s.body), Err(e) => short(e.to_string()) }); }
        }
        "verbs" => {
            let t = num(2, 1.0);
            for (name, s) in [("rod", rod(t, P).unwrap()), ("spring", spring(t, 5e-3, (P, P), 2e-3).unwrap()), ("bar", bar(0.25))] {
                let b = &s.body; let top = if name == "bar" { 0.02 } else if name == "rod" { P * t } else { 2e-3 * t };
                println!("== {name} {} {}", vol(b), walls(b));
                let zup = Vec3::new(0., 0., 1.);
                for (what, o, n) in [("mid square", 0.5 * top, zup), ("off square", 0.31 * top, zup), ("through axis", 0.0, Vec3::new(1., 0., 0.)), ("oblique", 0.5 * top, Vec3::new(0.3, 0.2, 1.0))] {
                    let pl = topo::splitting::SplitPlane { origin: Point3::new(0., 0., o), normal: UnitVec3::squared(n) };
                    if let Some(r) = guard(&format!("split {what}"), || topo::splitting::split(b, &pl, tol())) { match r { Err(e) => println!("    {}", short(e.to_string())), Ok(r) => for p in [&r.above, &r.below] { println!("    {}", p.body().map_or("empty".into(), |b| format!("{} {}", vol(b), walls(b)))); } } }
                }
                let brick = |lo: Point3<f64>, hi: Point3<f64>| -> topo::AtRestBody<f64> { sweep::test_support::at_rest(&sweep::test_support::brick::<f64>((lo.x, hi.x), (lo.y, hi.y), (lo.z, hi.z), tol()), tol()) };
                let shapes = [("outside", brick(Point3::new(0.05, 0.05, 0.05), Point3::new(0.06, 0.06, 0.06))), ("round it", brick(Point3::new(-0.02, -0.02, -0.02), Point3::new(0.021, 0.022, 0.05))), ("crossing", brick(Point3::new(0.0, 0.0, 0.4 * top), Point3::new(0.02, 0.02, 0.05))), ("square cut", brick(Point3::new(-0.02, -0.02, 0.5 * top), Point3::new(0.021, 0.022, 0.05))), ("on the end", brick(Point3::new(-0.02, -0.02, top), Point3::new(0.021, 0.022, 0.05)))];
                for (what, k) in &shapes { for op in ["union", "minus", "rminus", "meet"] {
                    let r = guard(&format!("{op} {what}"), || match op { "union" => topo::union(b, k, tol()), "minus" => topo::subtract(b, k, tol()), "rminus" => topo::subtract(k, b, tol()), _ => topo::intersect(b, k, tol()) });
                    if let Some(r) = r { match r { Err(e) => println!("    refused {}", short(e.to_string())), Ok(r) => println!("    {}", r.body().map_or("EMPTY".into(), |b| format!("{:?} {} {}", b.kind, vol(&b.body), walls(&b.body)))) } }
                } }
                for (what, e) in [("strut", s.seams[0][0])].into_iter().chain(b.edges().filter(|(k, _)| !s.seams[0].contains(k)).take(1).map(|(k, _)| ("rim", k))) { if let Some(r) = guard(&format!("fillet {what}"), || sweep::fillet::fillet_edges(b, &[e], 1e-5, tol())) { println!("    {}", match r { Ok(f) => format!("BUILT {}", vol(&f.body)), Err(e) => short(e.to_string()) }); }
                    if let Some(r) = guard(&format!("chamfer {what}"), || sweep::chamfer::chamfer_edges(b, &[e], 1e-5, tol())) { println!("    {}", match r { Ok(f) => format!("BUILT {}", vol(&f.body)), Err(e) => short(e.to_string()) }); } }
                if a.len() > 3 { if let Some(r) = guard("shell", || topo::shell(b, 1e-5, tol(), geom_core::WorkAllowance::ONE)) { println!("    {}", match r { Ok(f) => format!("BUILT {}", vol(&f.body)), Err(e) => short(e.to_string()) }); } }
                let motion = sweep::test_support::sketch_from_axes(Point3::new(7.3, -3.1, 2.7), Vec3::new(1., 2., 0.3), Vec3::new(-0.4, 0.1, 1.), tol()).frame();
                let mv = guard("move", || b.moved(&motion, tol())).unwrap(); match &mv { Ok(m) => println!("    {} {}", vol(m), walls(m)), Err(e) => println!("    {}", short(e.to_string())) }
                let mi = guard("mirror", || b.moved_by(&topo::Isometry::Improper(topo::Reflection::across(Point3::new(0.1, 0.02, 0.3), Vec3::new(1., -0.3, 0.8), tol()).unwrap()), tol())).unwrap(); match &mi { Ok(m) => { println!("    {} {}", vol(m), walls(m)); println!("    tier3 again {:?}", topo::validate_geometric(&**m, tol()).is_ok()); match mesh::tessellate(m, 1e-4, tol()) { Ok(x) => println!("    mesh {}", x.positions.len()), Err(e) => println!("    mesh {e}") } } Err(e) => println!("    {}", short(e.to_string())) }
                for (w, b) in [("own", Some(b)), ("mirrored", mi.as_ref().ok()), ("moved", mv.as_ref().ok())] { let Some(b) = b else { continue }; match guard(&format!("step {w}"), || step_export::step_string(b, &Default::default(), tol())) { Some(Ok(f)) => { println!("    header {}", f.lines().find(|l| l.contains("FILE_DESCRIPTION")).unwrap_or("?")); match guard("step back", || step_import::import_step(&f, &Default::default(), tol())) { Some(Ok(step_import::StepImport::Solid { body, .. })) => println!("    back {} faces {}", vol(&body), walls(&body)), Some(Ok(_)) => println!("    not solid"), Some(Err(e)) => println!("    refused {}", short(e.to_string())), None => {} } } Some(Err(e)) => println!("    {}", short(e.to_string())), None => {} } }
            }
        }
        _ => panic!(),
    }
}
