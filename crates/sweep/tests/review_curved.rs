//! Reviewer probes: door-built bodies, curved and plane, across the band's
//! edge, with the closed-form thickness that says which side they are on.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom_core::{Affine3, Band, Interval, Point2, Point3, Tol, Vec3};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support as ts;
use topo::Body;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};

fn tol() -> Tol { Tol::witness() }
fn k() -> f64 { Band::linear(tol()).unwrap().escalate() }
type Tally = BTreeMap<String, usize>;

/// `inside`: the closed form says the body is within the band of itself.
fn verdict<T>(what: &str, body: &Body<T>, inside: Option<bool>, tally: &mut Tally)
where T: geom_core::Decide + geom_core::Bounds + geom_core::CertifiedBounds + topo::CertifiedPolicy + geom_core::Certifies + topo::AtRestPolicy + geom_brep::ScalarLanes {
    let scalar = std::any::type_name::<T>().rsplit("::").next().unwrap();
    let mut n = |s: String| *tally.entry(s).or_default() += 1;
    let t = match inside { Some(true) => "IN", Some(false) => "VALID", None => "?" };
    let g = match topo::geometric(body, tol()) {
        Ok(g) => g,
        Err(e) => { n(format!("{scalar} {t}: tier3 refuses")); println!("  tier3 {scalar} {what}: {}", format!("{e:?}").chars().take(160).collect::<String>()); return }
    };
    let faces = body.faces().map(|(f, _)| f).collect();
    let pairs = std::env::var("REVIEW_PAIRS").ok().and_then(|p| p.parse().ok()).unwrap_or(16_384);
    let s = std::time::Instant::now();
    let r = topo::clearance::embedded(&g, faces, Band::linear(tol()).unwrap(), Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: pairs });
    let secs = s.elapsed().as_secs_f64();
    let v = format!("{:?}", r.verdict);
    let short: String = v.chars().take(230).collect();
    let ok = matches!(r.verdict, Embedding::Embedded);
    let bad = matches!((inside, ok), (Some(true), true) | (Some(false), false));
    let kind = v.split([' ', '{']).next().unwrap().to_owned();
    n(format!("{scalar} {t}: {kind}"));
    println!("{} {scalar} {what}: {t} -> {short} splits {} {secs:.2}s", if bad { "DISAGREE" } else { "ok" }, r.receipt.splits);
}

fn in_poses(what: &str, body: &Body<f64>, inside: Option<bool>, tally: &mut Tally) {
    verdict(&format!("{what} as built"), body, inside, tally);
    let fin = match catch_unwind(AssertUnwindSafe(|| ts::finished("probe", body.clone(), tol()))) { Ok(f) => f, Err(_) => { println!("  not finished {what}"); return } };
    let axis = Vec3::new(1.0, 2.0, 3.0) * (1.0 / 14.0_f64.sqrt());
    let turn = geom_core::test_support::rigid(&Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.1), axis, 0.7), tol());
    use topo::FinishedBody as _;
    match fin.moved(&turn, tol()) { Ok(b) => verdict(&format!("{what} turned"), &b, inside, tally), Err(_) => println!("  turn refused {what}") }
}

fn prism<T: geom_core::Decide + topo::AtRestPolicy>(v: &[(f64, f64, f64)], h: f64) -> Option<Body<T>> {
    let f = |x: f64| T::from_f64(x);
    let v = v.iter().map(|&(x, y, b)| (Point2::new(f(x), f(y)), f(b))).collect();
    catch_unwind(AssertUnwindSafe(|| ts::prism::<T>(v, f(h), tol()))).ok()
}

fn both(what: &str, v: &[(f64, f64, f64)], h: f64, inside: Option<bool>, tally: &mut Tally) {
    match prism::<f64>(v, h) { Some(b) => in_poses(what, &b, inside, tally), None => { *tally.entry("f64: unbuilt".into()).or_default() += 1; println!("  unbuilt {what}") } }
    if let Some(b) = prism::<Interval>(v, h) { verdict(what, &b, inside, tally) }
}

fn say(t: &Tally) { for (k, n) in t { println!("TALLY {k}: {n}"); } }
const KS: [f64; 6] = [0.5, 0.9, 1.1, 2.0, 10.0, 1000.0];

/// A chord and its arc, the arc `m` bands off the chord; and a crescent
/// between two arcs `m` bands apart at their middles.
#[test]
fn segments() {
    let mut t = Tally::new();
    for l in [1e-2, 1.0] { for m in KS {
        let s = m * k();
        let b = 2.0 * s / l;
        both(&format!("segment l {l} m {m}"), &[(0.0, 0.0, 0.0), (l, 0.0, b)], 0.3 * l, Some(m < 1.0), &mut t);
        // Crescent: lower arc of sagitta 0.2l below, upper returning 0.2l - s.
        let (lo, up) = (0.4, 0.4 - b);
        both(&format!("crescent l {l} m {m}"), &[(0.0, 0.0, lo), (l, 0.0, -up)], 0.3 * l, Some(m < 1.0), &mut t);
    } }
    say(&t);
}

/// A D-hole's web: a block whose wall is an arc bulging to `m` bands of the
/// far wall, sharing nothing with it; and one meeting it at a shared edge
/// first, the arc's far end `m` bands off.
#[test]
fn webs() {
    let mut t = Tally::new();
    for m in KS {
        let d = m * k();
        // top wall bulges down to d over the floor.
        let sag = 0.25;
        both(&format!("web m {m}"), &[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, sag + d, sag * 2.0 * -1.0), (0.0, sag + d, 0.0)], 0.4, Some(m < 1.0), &mut t);
    }
    say(&t);
}

/// Plane prisms a profile builds: a thin wedge, its groove, a step.
#[test]
fn plane_prisms() {
    let mut t = Tally::new();
    for r in [1e-2, 1.0] { for m in KS {
        let h = m * k();
        both(&format!("wedge r {r} m {m}"), &[(0.0, 0.0, 0.0), (r, 0.0, 0.0), (r, h, 0.0)], r, Some(m < 1.0), &mut t);
        both(&format!("groove r {r} m {m}"), &[(-r, -r, 0.0), (r, -r, 0.0), (r, r, 0.0), (0.5 * h, r, 0.0), (0.0, 0.0, 0.0), (-0.5 * h, r, 0.0), (-r, r, 0.0)], r, Some(m < 1.0), &mut t);
        both(&format!("step r {r} m {m}"), &[(0.0, 0.0, 0.0), (r, 0.0, 0.0), (r, h, 0.0), (2.0 * r, h, 0.0), (2.0 * r, 2.0 * r, 0.0), (0.0, 2.0 * r, 0.0)], r, Some(m < 1.0), &mut t);
    } }
    say(&t);
}

fn boolean(what: &str, a: Body<f64>, b: Body<f64>, op: &str, inside: Option<bool>, t: &mut Tally) {
    let r = catch_unwind(AssertUnwindSafe(|| {
        let (a, b) = (ts::finished("a", a, tol()), ts::finished("b", b, tol()));
        match op { "u" => topo::union(&a, &b, tol()), "i" => topo::intersect(&a, &b, tol()), _ => topo::subtract(&a, &b, tol()) }
    }));
    match r {
        Ok(Ok(topo::BooleanResult::Body(bb))) => in_poses(what, &bb.body, inside, t),
        Ok(Ok(_)) => println!("  {what}: no body"),
        Ok(Err(e)) => { println!("  {what}: the door refuses: {}", format!("{e:?}").chars().take(200).collect::<String>()); *t.entry("door refuses".into()).or_default() += 1 }
        Err(_) => println!("  {what}: door panics"),
    }
}

/// Bodies the booleans make at the band: a rod shaved by a block (a
/// segment), a rod bored to `m` bands of its wall, a corner sliced off a
/// block, a slot cut to `m` bands of the far wall.
#[test]
fn cuts() {
    let mut t = Tally::new();
    let rod = |r: f64, c: Point2<f64>, z: f64, h: f64| ts::cylinder_of_arcs_at(4, r, c, z, h, tol());
    let brick = |x: (f64, f64), y: (f64, f64), z: (f64, f64)| ts::brick::<f64>(x, y, z, tol());
    for m in [0.5, 1.1, 2.0, 20.0, 1000.0] {
        let d = m * k();
        boolean(&format!("rod within a block m {m}"), rod(1.0, Point2::new(0.0, 0.0), 0.0, 1.0), brick((1.0 - d, 3.0), (-2.0, 2.0), (-1.0, 2.0)), "i", Some(m < 1.0), &mut t);
        boolean(&format!("rod less a block m {m}"), rod(1.0, Point2::new(0.0, 0.0), 0.0, 1.0), brick((1.0 - d, 3.0), (-2.0, 2.0), (-1.0, 2.0)), "d", None, &mut t);
        boolean(&format!("block bored near its wall m {m}"), brick((-2.0, 1.0 + d), (-2.0, 2.0), (0.0, 1.0)), rod(1.0, Point2::new(0.0, 0.0), -1.0, 3.0), "d", Some(m < 1.0), &mut t);
        boolean(&format!("slotted block m {m}"), brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0)), brick((0.3, 0.6), (-1.0, 1.0 - d), (-1.0, 2.0)), "d", Some(m < 1.0), &mut t);
        boolean(&format!("boss on a plate m {m}"), brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0)), brick((0.2, 0.7), (0.2, 0.7), (0.5, 1.0 + d)), "u", None, &mut t);
    }
    say(&t);
}

/// Cones, balls and rings: a ball's cap and a cone's segment by `m` bands,
/// and a ring sunk in a plate, tilted so that the cut's two horns stand
/// beside a neck the ring clears by about `m` bands.
#[test]
fn rounds() {
    let mut t = Tally::new();
    let brick = |x: (f64, f64), y: (f64, f64), z: (f64, f64)| ts::brick::<f64>(x, y, z, tol());
    for m in [0.5, 1.1, 5.0, 1000.0] {
        let d = m * k();
        boolean(&format!("ball's cap m {m}"), ts::ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol()), brick((-2.0, 2.0), (-2.0, 2.0), (1.0 - d, 3.0)), "i", Some(m < 1.0), &mut t);
        boolean(&format!("ball's cap across its pole m {m}"), ts::ball_poled_y(1.0, Vec3::new(0.0, 0.0, 0.0), tol()), brick((-2.0, 2.0), (-2.0, 2.0), (1.0 - d, 3.0)), "i", Some(m < 1.0), &mut t);
        // A frustum's side cut by a vertical plane m bands inside its small rim's extent.
        let cone = catch_unwind(|| ts::revolved_about_y(vec![(Point2::new(0.0, 0.0), 0.0), (Point2::new(1.5, 0.0), 0.0), (Point2::new(1.0, 1.0), 0.0), (Point2::new(0.0, 1.0), 0.0)], sweep::Revolution::Full, tol()));
        if let Ok(c) = cone { boolean(&format!("cone's side m {m}"), c, brick((1.0 - d, 3.0), (-1.0, 2.0), (-3.0, 3.0)), "i", None, &mut t); }
    }
    say(&t);
}

fn describe(b: &Body<f64>) {
    let pts: BTreeMap<_, _> = b.vertex_points().map(|(v, p)| (v, p)).collect();
    for (f, _) in b.faces() {
        let vs: Vec<_> = pts.iter().filter(|(v, _)| b.faces_of_vertex(**v).is_some_and(|fs| fs.contains(&f)))
            .map(|(v, p)| format!("{v:?}({:.9},{:.9},{:.3})", p.x, p.y, p.z)).collect();
        println!("  FACE {f:?} {:?} {}", topo::query::face_surface_kind(b, f), vs.join(" "));
    }
}

/// The rod's segment on its own, its faces named, from a depth in the
/// environment (`REVIEW_M`), its wall in `REVIEW_N` arcs.
#[test]
fn rod_segment() {
    let m: f64 = std::env::var("REVIEW_M").ok().and_then(|x| x.parse().ok()).unwrap_or(2.0);
    let n: usize = std::env::var("REVIEW_N").ok().and_then(|x| x.parse().ok()).unwrap_or(4);
    let mut t = Tally::new();
    let d = m * k();
    let rod = ts::finished("rod", ts::cylinder_of_arcs_at(n, 1.0, Point2::new(0.0, 0.0), 0.0, 1.0, tol()), tol());
    let brick = ts::finished("brick", ts::brick::<f64>((1.0 - d, 3.0), (-2.0, 2.0), (-1.0, 2.0), tol()), tol());
    let Ok(topo::BooleanResult::Body(bb)) = topo::intersect(&rod, &brick, tol()) else { println!("no body"); return };
    describe(&bb.body);
    verdict(&format!("rod segment m {m} n {n}"), &bb.body, Some(m < 1.0), &mut t);
}

macro_rules! poly { ($($n:ident),*) => { $(
    mod $n {
        #[test] fn at_f64() { topo::review_poly::at_f64::$n() }
        #[test] fn at_interval() { topo::review_poly::at_interval::$n() }
    }
)* } }
poly!(probe_tetra, probe_prisms, probe_tongues, probe_arms, probe_stars, probe_rounding);

#[test] fn neck() { topo::review_poly::necks::probe_neck() }

/// A rod met with a block whose face leans, so that the segment is `m`
/// bands deep at one end and a tenth deep at the other.
#[test]
fn tapered_rod() {
    let mut t = Tally::new();
    for m in [1.5, 5.0, 50.0, 1000.0] {
        let d = m * k();
        // The leaning wall x = 1 - d - 0.1 z, as a prism along y.
        let v: Vec<(Point2<f64>, f64)> = [(1.0 - d + 0.1, -1.0), (3.0, -1.0), (3.0, 2.0), (1.0 - d - 0.2, 2.0)].iter().map(|&(x, z)| (Point2::new(x, -z), 0.0)).rev().collect();
        let plane = ts::sketch_from_axes(Point3::new(0.0, -2.0, 0.0), Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0), tol());
        let Ok(wedge) = catch_unwind(AssertUnwindSafe(|| ts::prism_on::<f64>(plane, v, 4.0, tol()))) else { println!("  wedge unbuilt"); continue };
        boolean(&format!("tapered rod m {m}"), ts::cylinder_of_arcs_at(4, 1.0, Point2::new(0.0, 0.0), 0.0, 1.0, tol()), wedge, "i", None, &mut t);
    }
    say(&t);
}
