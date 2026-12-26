//! Throwaway review probe: several regions through every sweep and its readers.
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Point2, Point3, Tol, Vec2};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, ValidatedProfile, test_support::bulge_loop};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;
use sweep::*;
use topo::{AtRestBody, Body, BooleanResult};

fn tol() -> Tol { Tol::witness() }
fn poly(p: &[(f64, f64)]) -> ProfileLoop<f64> { ProfileLoop::polygon(p.iter().map(|&(x, y)| Point2::new(x, y)).collect::<Vec<_>>()) }
fn rect(x: f64, y: f64, w: f64, h: f64) -> ProfileLoop<f64> { poly(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)]) }
fn disc(x: f64, y: f64, r: f64) -> ProfileLoop<f64> { bulge_loop(vec![(Point2::new(x - r, y), 1.0), (Point2::new(x + r, y), 1.0)]) }
fn val(l: Vec<ProfileLoop<f64>>) -> ValidatedProfile<f64> { Profile::new(SketchPlane::xy(), l).validate(tol()).unwrap() }
fn ay() -> RevolveAxis<f64> { RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) } }
fn vol(b: &AtRestBody<f64>) -> f64 { topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())).unwrap().enclosure.volume }
fn ext(d: f64) -> Extrusion<f64> { Extrusion::Distance { depth: d, side: ExtrudeSide::Along, slide: Vec2::new(0.0, 0.0) } }

fn check(what: &str, b: &AtRestBody<f64>, want: f64, solids: usize) {
    let t3 = topo::test_support::validate_completed(b, tol());
    let v = vol(b);
    let ns = b.solids().count();
    let ok = t3.is_ok() && ((v - want) / want).abs() < 1e-9 && ns == solids;
    let mesh = mesh::tessellate(b, 0.01, tol()).map(|m| (mesh::validate::check_mesh(&m).is_ok(), mesh::validate::signed_volume(&m))).map_err(|e| format!("{e}"));
    let step = step_export::step_string(b, &Default::default(), tol()).map(|s| s.matches("MANIFOLD_SOLID_BREP(").count() + s.matches("BREP_WITH_VOIDS(").count()).map_err(|e| e.to_string());
    println!("{} {what}: v={v:.9} want={want:.9} solids={ns} t3={:?} mesh={mesh:?} step_solids={step:?}", if ok { "ok  " } else { "FAIL" }, t3.is_ok());
    if let Err(e) = t3 { println!("     tier3: {}", format!("{e:?}").chars().take(300).collect::<String>()); }
}
fn guard(what: &str, f: impl FnOnce()) {
    if catch_unwind(AssertUnwindSafe(f)).is_err() { println!("PANIC {what}"); }
}
fn body_of(r: BooleanResult<f64>) -> AtRestBody<f64> { match r { BooleanResult::Body(b) => b.body, BooleanResult::Empty => panic!("empty") } }

fn builds() {
    // target rings: disc in disc in disc in disc, islands three deep, with a satellite
    let rings = || vec![disc(10.0, 0.0, 4.0), disc(10.0, 0.0, 3.0), disc(10.0, 0.0, 2.0), disc(10.0, 0.0, 1.0), rect(20.0, -1.0, 2.0, 2.0)];
    let area = PI * (16.0 - 9.0 + 4.0 - 1.0);
    guard("rings extrude", || check("rings extrude", &extrude(&val(rings()), ext(2.0), tol()).unwrap().body, 2.0 * (area + 4.0), 3));
    guard("rings extrude neg", || check("rings extrude neg", &extrude(&val(rings()), ext(-2.0), tol()).unwrap().body, 2.0 * (area + 4.0), 3));
    let moment = area * 10.0 + 4.0 * 21.0;
    for (n, r, th) in [("full", Revolution::Full, 2.0 * PI), ("half", Revolution::Partial(PI), PI), ("-half", Revolution::Partial(-PI), PI), ("5.9", Revolution::Partial(5.9), 5.9)] {
        guard(n, || check(&format!("rings revolve {n}"), &revolve(&val(rings()), ay(), r, tol()).unwrap().body, th * moment, 3));
    }
    // every order of the rings: same volumes, revolve full
    let base = rings();
    let mut bad = 0; let mut n = 0;
    let mut idx = vec![0, 1, 2, 3, 4];
    loop {
        let l: Vec<_> = idx.iter().map(|&i| base[i].clone()).collect();
        let v = vol(&revolve(&val(l), ay(), Revolution::Full, tol()).unwrap().body);
        n += 1;
        if ((v - 2.0 * PI * moment) / v).abs() > 1e-12 { bad += 1; }
        // next permutation
        let Some(i) = (0..4).rev().find(|&i| idx[i] < idx[i + 1]) else { break };
        let j = (0..5).rev().find(|&j| idx[j] > idx[i]).unwrap();
        idx.swap(i, j); idx[i + 1..].reverse();
    }
    println!("{} order: {n} orders, {bad} volumes off", if bad == 0 { "ok  " } else { "FAIL" });
    // axis: C with ball in its gap; ball touches axis; a torus ring island in a hole; and left side
    let c = poly(&[(0.0, 0.0), (4.0, 0.0), (4.0, 6.0), (0.0, 6.0), (0.0, 5.0), (3.0, 5.0), (3.0, 1.0), (0.0, 1.0)]);
    let ball = bulge_loop(vec![(Point2::new(0.0, 2.0), 1.0), (Point2::new(0.0, 4.0), 0.0)]);
    let tor = disc(2.0, 3.0, 0.25);
    let above = rect(0.0, 7.0, 1.0, 1.0);
    let v = PI * (96.0 - 36.0) + 4.0 / 3.0 * PI + 2.0 * PI * 2.0 * PI * 0.0625 + PI;
    for flip in [false, true] {
        let mut l = vec![c.clone(), ball.clone(), tor.clone(), above.clone()];
        if flip { l.reverse(); }
        guard("axis", || check(&format!("axis full flip={flip}"), &revolve(&val(l.clone()), ay(), Revolution::Full, tol()).unwrap().body, v, 4));
        guard("axis", || check(&format!("axis half flip={flip}"), &revolve(&val(l.clone()), ay(), Revolution::Partial(PI), tol()).unwrap().body, v / 2.0, 4));
        guard("axis", || check(&format!("axis 1rad flip={flip}"), &revolve(&val(l), ay(), Revolution::Partial(1.0), tol()).unwrap().body, v / (2.0 * PI), 4));
    }
    // reflected (left of the axis)
    let l = vec![poly(&[(0.0, 0.0), (0.0, 1.0), (-3.0, 1.0), (-3.0, 5.0), (0.0, 5.0), (0.0, 6.0), (-4.0, 6.0), (-4.0, 0.0)]), rect(-1.0, 2.0, 1.0, 2.0)];
    guard("left", || { let r = revolve(&val(l), ay(), Revolution::Full, tol()).unwrap(); println!("     cavities {:?}", r.cavities); check("left full", &r.body, PI * 62.0, 2) });
    // slid
    guard("slid", || check("slid", &extrude(&val(vec![rect(0.0, 0.0, 6.0, 6.0), rect(1.0, 1.0, 4.0, 4.0), rect(2.5, 2.5, 1.0, 1.0)]), Extrusion::Distance { depth: 1.0, side: ExtrudeSide::Along, slide: Vec2::new(0.4, 0.3) }, tol()).unwrap().body, 21.0, 2));
}

fn readers() {
    let word = || vec![rect(0.0, 0.0, 6.0, 6.0), rect(1.0, 1.0, 4.0, 4.0), rect(2.0, 2.0, 2.0, 2.0), disc(9.0, 3.0, 1.0)];
    let area = 24.0 + PI;
    let t = extrude(&val(word()), ext(2.0), tol()).unwrap();
    let plate = |z0: f64, d: f64| {
        
        let q = SketchPlane::<f64>::xy();
        let _ = q;
        let b = extrude(&val(vec![rect(-2.0, -2.0, 14.0, 10.0)]), ext(d), tol()).unwrap().body;
        (b, z0)
    };
    let (pl, _) = plate(0.0, 3.0);
    guard("sub", || check("plate - word", &body_of(topo::subtract(&pl, &t.body, tol()).unwrap()), 420.0 - 2.0 * area, 1));
    guard("int", || check("plate & word", &body_of(topo::intersect(&pl, &t.body, tol()).unwrap()), 2.0 * area, 3));
    guard("uni", || check("plate | word", &body_of(topo::union(&pl, &t.body, tol()).unwrap()), 420.0, 1));
    let (thin, _) = plate(0.0, 1.0);
    guard("through", || check("word - thin plate", &body_of(topo::subtract(&t.body, &thin, tol()).unwrap()), area, 3));
    guard("cut thro", || check("thin - word (through)", &body_of(topo::subtract(&thin, &t.body, tol()).unwrap()), 140.0 - area, 2));
    // fillet the island's top rim and the plate's, one ask over two solids
    let tr = |li: usize| t.walls[li].iter().map(|w| w.top_rim).collect::<Vec<_>>();
    for (n, e) in [("island top", tr(2)), ("outer top", tr(0)), ("disc top", tr(3)), ("two solids", [tr(2), tr(0)].concat())] {
        match catch_unwind(AssertUnwindSafe(|| sweep::blend::fillet_edges(&t.body, &e, 0.1, tol()))) {
            Ok(Ok(f)) => println!("ok   fillet {n}: v={} (word {})", vol(&topo::test_support::finished("f", topo::Body::clone(&f.body), tol())), 2.0 * area),
            Ok(Err(e)) => println!("ref  fillet {n}: {e}"),
            Err(_) => println!("PANIC fillet {n}"),
        }
    }
    let r = revolve(&val(vec![rect(5.0, 0.0, 6.0, 6.0), rect(6.0, 1.0, 4.0, 4.0), rect(7.0, 2.0, 2.0, 2.0)]), ay(), Revolution::Full, tol()).unwrap();
    let big = extrude(&val(vec![rect(-20.0, -1.0, 40.0, 3.0)]), ext(30.0), tol()).unwrap().body;
    guard("rev cut", || match topo::subtract(&r.body, &big, tol()) { Ok(b) => { let b = body_of(b); println!("     revolved minus half-slab: v={} solids={}", vol(&b), b.solids().count()); }, Err(e) => println!("ref  revolved cut: {e}") });
}

fn path() {
    // Two regions, a path that comes round and crosses its own first leg.
    let line = |l| PathLeg::Line { length: l };
    let turn = |x: f64, a: f64| PathLeg::Turn { axis: RevolveAxis { origin: Point2::new(x, 0.0), dir: Vec2::new(0.0, 1.0) }, angle: a };
    for (n, loops) in [("one", vec![rect(0.0, 0.0, 1.0, 1.0)]), ("two", vec![rect(0.0, 0.0, 1.0, 1.0), rect(1.5, 0.0, 1.0, 1.0)])] {
        let legs = [line(10.0), turn(5.0, 1.5 * PI), line(12.0)];
        match catch_unwind(AssertUnwindSafe(|| path_sweep(&val(loops), &legs, tol()))) {
            Ok(Ok(t)) => { let t3 = topo::test_support::validate_completed(&t.body, tol()); println!("     path crossing itself, {n}: built, solids={} v={} t3={}", t.body.solids().count(), vol(&t.body), t3.map(|_| "ok".to_string()).unwrap_or_else(|e| format!("{e:?}").chars().take(200).collect())); }
            Ok(Err(e)) => println!("ref  path crossing itself, {n}: {}", e.to_string().chars().take(400).collect::<String>()),
            Err(_) => println!("PANIC path {n}"),
        }
    }
    let vp = val(vec![disc(1.0, 0.0, 0.5), rect(3.0, 0.0, 1.0, 1.0)]);
    let t = path_sweep(&vp, &[line(2.0), turn(20.0, FRAC_PI_2), line(1.0)], tol()).unwrap();
    check("path disc+rect", &t.body, 3.0 * (PI / 4.0 + 1.0) + FRAC_PI_2 * (19.0 * PI / 4.0 + 16.5), 2);
}

fn skins() {
    use sweep::{LoftMatch, loft_body, sweep_body};
    let two = || vec![rect(0.0, 0.0, 1.0, 1.0), rect(2.0, 0.0, 1.0, 1.0)];
    let one = || vec![rect(0.0, 0.0, 1.0, 1.0)];
    let pl = |z: f64| SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
    let show = |w: &str, r: Result<sweep::Lofted<f64>, sweep::LoftError>| println!("  {w}: {}", match r { Ok(l) => format!("BUILT v={}", vol(&l.body)), Err(e) => e.to_string().chars().take(330).collect() });
    show("two+two, one place too few", loft_body(&[two(), two()], &[pl(0.0)], &LoftMatch::InOrder, 1, tol()));
    show("two+two, degree 0", loft_body(&[two(), two()], &[pl(0.0), pl(1.0)], &LoftMatch::InOrder, 0, tol()));
    show("two+two, degree 5", loft_body(&[two(), two()], &[pl(0.0), pl(1.0)], &LoftMatch::InOrder, 5, tol()));
    show("two+crossing", loft_body(&[two(), vec![rect(0.0, 0.0, 2.0, 2.0), rect(1.0, 1.0, 2.0, 2.0)]], &[pl(0.0), pl(1.0)], &LoftMatch::InOrder, 1, tol()));
    show("two+two", loft_body(&[two(), two()], &[pl(0.0), pl(1.0)], &LoftMatch::InOrder, 1, tol()));
    show("one+two+two", loft_body(&[one(), two(), two()], &[pl(0.0), pl(1.0), pl(2.0)], &LoftMatch::InOrder, 1, tol()));
    for i in 0..2 { show(&format!("recourse: region {i} alone"), loft_body(&[vec![two()[i].clone()], vec![two()[i].clone()]], &[pl(0.0), pl(1.0)], &LoftMatch::InOrder, 1, tol())); }
    let path = |k: f64| geom::NurbsCurve3::new(geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(), [0.0, k].map(|z| Point3::new(0.0, 0.0, z)).to_vec(), vec![1.0; 2]).unwrap();
    show("station two", sweep_body(&two(), SketchPlane::xy(), &path(1.0), 3, 1, tol()));
    show("station two, degree 7", sweep_body(&two(), SketchPlane::xy(), &path(1.0), 3, 7, tol()));
    show("station two, path of no length", sweep_body(&two(), SketchPlane::xy(), &path(0.0), 3, 1, tol()));
    show("station recourse", sweep_body(&one(), SketchPlane::xy(), &path(1.0), 3, 1, tol()));
}

fn timing() {
    println!("n regions | validate | extrude | revolve full | revolve partial | subtract | mesh  (s)");
    for n in [10usize, 50, 100, 200, 400, 1000] {
        let side = (n as f64).sqrt().ceil() as usize;
        let loops: Vec<_> = (0..n).map(|i| rect(1.0 + 2.0 * (i % side) as f64, 2.0 * (i / side) as f64, 1.0, 1.0)).collect();
        let t = Instant::now(); let vp = val(loops); let a = t.elapsed().as_secs_f64();
        let t = Instant::now(); let e = extrude(&vp, ext(1.0), tol()).unwrap(); let b = t.elapsed().as_secs_f64();
        let c = if n <= 400 { let t = Instant::now(); let r = revolve(&vp, ay(), Revolution::Full, tol()).unwrap(); assert_eq!(r.regions.len(), n); t.elapsed().as_secs_f64() } else { f64::NAN };
        let d = if n <= 400 { let t = Instant::now(); let _ = revolve(&vp, ay(), Revolution::Partial(1.0), tol()).unwrap(); t.elapsed().as_secs_f64() } else { f64::NAN };
        let s = 2.0 * side as f64 + 2.0;
        let f = if n <= 200 { let pl = extrude(&val(vec![rect(-1.0, -1.0, s, s)]), ext(2.0), tol()).unwrap().body; let t = Instant::now(); let _ = topo::subtract(&pl, &e.body, tol()).unwrap(); t.elapsed().as_secs_f64() } else { f64::NAN };
        let t = Instant::now(); let _ = mesh::tessellate(&e.body, 0.01, tol()).unwrap(); let g = t.elapsed().as_secs_f64();
        println!("{n:5} | {a:.3} | {b:.3} | {c:.3} | {d:.3} | {f:.3} | {g:.3}");
        if a + b + c.max(0.0) + d.max(0.0) + f.max(0.0) > 40.0 { println!("stopping"); break; }
    }
}

fn cross() {
    let (a, b) = (disc(0.5, 0.0, 0.5), disc(2.0, 0.2, 0.5));
    let legs = [PathLeg::Line { length: 10.0 }, PathLeg::Turn { axis: RevolveAxis { origin: Point2::new(5.0, 0.0), dir: Vec2::new(0.0, 1.0) }, angle: 1.5 * PI }, PathLeg::Line { length: 12.0 }];
    for (n, loops) in [("one disc", vec![a.clone()]), ("two discs", vec![a.clone(), b.clone()])] {
        match catch_unwind(AssertUnwindSafe(|| path_sweep(&val(loops), &legs, tol()))) {
            Ok(Ok(t)) => { println!("  {n}: BUILT solids={} v={} tier3={}", t.body.solids().count(), vol(&t.body), match topo::test_support::validate_completed(&t.body, tol()) { Ok(_) => "ok".into(), Err(e) => format!("{e:?}").chars().take(200).collect::<String>() });
                let block = extrude(&val(vec![rect(-1.0, -5.0, 4.5, 12.0)]), ext(9.0), tol()).unwrap().body;
                println!("      cut with a block: {}", match catch_unwind(AssertUnwindSafe(|| topo::intersect(&t.body, &block, tol()))) { Ok(Ok(r)) => { let r = body_of(r); format!("v={} solids={}", vol(&r), r.solids().count()) } Ok(Err(e)) => e.to_string().chars().take(250).collect(), Err(_) => "PANIC".into() }); }
            Ok(Err(e)) => println!("  {n}: refused: {}", e.to_string().chars().take(200).collect::<String>()),
            Err(_) => println!("  {n}: PANIC"),
        }
    }
}
fn fillets() {
    let ring = || vec![rect(0.0, 0.0, 6.0, 6.0), rect(1.0, 1.0, 4.0, 4.0)]; let isl = rect(2.0, 2.0, 2.0, 2.0);
    let mut all = ring(); all.push(isl.clone());
    let one = extrude(&val(all), ext(2.0), tol()).unwrap().body;
    let r = extrude(&val(ring()), ext(2.0), tol()).unwrap().body; let i = extrude(&val(vec![isl.clone()]), ext(2.0), tol()).unwrap().body;
    let u = body_of(topo::union(&r, &i, tol()).unwrap());
    let i2 = extrude(&val(vec![isl]), ext(1.7), tol()).unwrap().body; let u2 = body_of(topo::union(&r, &i2, tol()).unwrap());
    for (n, b, z) in [("one profile", &one, 2.0), ("two sweeps united", &u, 2.0), ("the island lower than the ring", &u2, 1.7), ("island alone", &i, 2.0)] {
        let edges: Vec<_> = topo::query::all_edges(b).into_iter().filter(|&k| { let e = b.get_edge(k).unwrap(); [e.he_plus, e.he_minus].iter().all(|h| { let v = b.get_half_edge(*h).unwrap().start; let c = b.get_point(b.get_vertex(v).unwrap().point).unwrap(); (c.z - z).abs() < 1e-9 && c.x > 1.5 && c.x < 4.5 && c.y > 1.5 && c.y < 4.5 }) }).collect();
        println!("  {n}: solids {} edges {}: {}", b.solids().count(), edges.len(), match sweep::blend::fillet_edges(b, &edges, 0.1, tol()) { Ok(f) => format!("built v={}", vol(&f.body)), Err(e) => e.to_string().chars().take(220).collect() });
    }
}
fn cuts() {
    println!("n | one word, one cut | one cut per region | word through (no pocket floor) | word & plate");
    for n in [12usize, 25, 50, 100] {
        let side = (n as f64).sqrt().ceil() as usize;
        let at = |i: usize| rect(1.0 + 2.0 * (i % side) as f64, 2.0 * (i / side) as f64, 1.0, 1.0);
        let s = 2.0 * side as f64 + 2.0; let plate = |d: f64| extrude(&val(vec![rect(-1.0, -1.0, s, s)]), ext(d), tol()).unwrap().body;
        let word = extrude(&val((0..n).map(at).collect()), ext(1.0), tol()).unwrap().body;
        let t = Instant::now(); let a = body_of(topo::subtract(&plate(2.0), &word, tol()).unwrap()); let ta = t.elapsed().as_secs_f64();
        let t = Instant::now(); let mut b = plate(2.0); for i in 0..n { let one = extrude(&val(vec![at(i)]), ext(1.0), tol()).unwrap().body; b = body_of(topo::subtract(&b, &one, tol()).unwrap()); } let tb = t.elapsed().as_secs_f64();
        let t = Instant::now(); let _ = topo::subtract(&plate(1.0), &word, tol()).unwrap(); let tc = t.elapsed().as_secs_f64();
        let t = Instant::now(); let _ = topo::intersect(&plate(2.0), &word, tol()).unwrap(); let td = t.elapsed().as_secs_f64();
        println!("{n:4} | {ta:.3} | {tb:.3} | {tc:.3} | {td:.3}   volumes agree {}", (vol(&a) - vol(&b)).abs() < 1e-9);
    }
}
fn nest() {
    // An even-depth contradiction: inside two loops that are not nested.
    let (_, mut rec) = Profile::new(SketchPlane::xy(), vec![rect(0.0, 0.0, 1.0, 1.0), rect(3.0, 0.0, 1.0, 1.0), rect(6.0, 0.0, 1.0, 1.0)]).validate_recording(tol()).unwrap();
    rec.loops[2].inside = vec![0, 1];
    println!("nest: loop 2 inside 0 and 1, which are apart: {:?}", rec.regions());
}

fn main() {
    let which = std::env::args().nth(1).unwrap_or_default();
    match which.as_str() { "builds" => builds(), "readers" => readers(), "path" => path(), "skins" => skins(), "timing" => timing(), "nest" => nest(), "cuts" => cuts(), "cross" => cross(), "fillets" => fillets(), _ => panic!("which?") }
    let _: Option<Body<f64>> = None;
}
