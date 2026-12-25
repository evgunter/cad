//! Whole Booleans of two bodies with arcs and flat faces, one moved or one
//! length boxed: main's reading of a conic against a plane beside head's.
use geom_brep::curve_face::pose::R11260_AS_MAIN;
use geom_core::k_stats::Bracket;
use geom_core::sym::with_session;
use geom_core::{Affine3, Interval, ParamSymbol, Point2, Point3, Real, RigidMotion, Sym, SymBudget, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::Revolution;
use sweep::test_support::{prism_at, revolved_about_y_at};
use test_utils::fuzz::Rng;
use topo::test_support::finished;
use topo::{Body, BooleanResult};

type Boxed = Sym<Interval>;
fn arg(n: usize) -> f64 { std::env::args().nth(n).unwrap().parse().unwrap() }

#[derive(Clone, Copy, Debug)]
struct Shape { kind: usize, turn: usize, at: [f64; 3], size: [f64; 3] }

fn shape<T: topo::AtRestPolicy + geom_core::Decide>(s: Shape, p: T, along: Option<usize>, tol: Tol) -> Body<T> {
    let k = T::from_f64;
    let pt = |x: T, y: T, b: f64| (Point2::new(x, y), k(b));
    let (q, h) = ((std::f64::consts::PI / 8.0).tan(), k(s.size[1]) + if along == Some(3) { p } else { T::zero() });
    let (z, o) = (T::zero(), k(s.size[0]));
    let body = match s.kind {
        0 => revolved_about_y_at(vec![pt(z, -h, 0.), pt(o, -h, 0.), pt(o, z, 0.), pt(z, z, 0.)], Revolution::Full, tol),
        1 => revolved_about_y_at(vec![pt(z, z, 0.), pt(o, z, q), pt(z, o, 0.)], Revolution::Partial(k(std::f64::consts::FRAC_PI_2)), tol),
        2 => prism_at(vec![pt(z, z, 0.), pt(o, z, q), pt(z, o, 0.)], z, h, tol),
        3 => prism_at(vec![pt(-o, z, 0.), pt(o, z, 1.)], z, h, tol),
        4 => prism_at(vec![pt(z, z, 0.), pt(o, z, 0.), pt(o, k(s.size[2]), 0.), pt(z, k(s.size[2]), 0.)], z, h, tol),
        _ => prism_at(vec![pt(o, z, 1.), pt(-o, z, 1.)], z, h, tol),
    };
    let axis = [Vec3::unit_z(), Vec3::unit_x(), Vec3::unit_y()][s.turn / 4];
    let turned = if s.turn % 4 == 0 { body } else {
        topo::transform_rigid(&body, &RigidMotion::rotation_about_axis_at(axis, s.turn % 4)).unwrap()
    };
    let c = |i: usize| k(s.at[i]) + if along == Some(i) { p } else { z };
    topo::transform_rigid(&turned, &RigidMotion::translation(Vec3::new(c(0), c(1), c(2))).unwrap()).unwrap()
}

/// A quarter-turn motion, whose entries are 0 and ±1.
trait Quarter<T: Real> { fn rotation_about_axis_at(axis: Vec3<T>, n: usize) -> RigidMotion<T>; }
impl<T: geom_core::Decide> Quarter<T> for RigidMotion<T> {
    fn rotation_about_axis_at(axis: Vec3<T>, n: usize) -> RigidMotion<T> {
        geom_core::test_support::rigid(
            &Affine3::rotation_about_axis(Point3::origin(), axis, T::from_f64(std::f64::consts::FRAC_PI_2 * n as f64)),
            Tol::witness(),
        )
    }
}

type Log = (Vec<String>, Vec<String>);
struct Said { what: String, ok: bool, log: Log }

fn op<T>(which: usize, a: &T::Finished, b: &T::Finished, tol: Tol, main: bool, vol: impl Fn(&BooleanResult<T>) -> String) -> Said
where T: topo::AtRestPolicy + geom_core::Decide + geom_core::Bounds {
    R11260_AS_MAIN.with(|m| m.set(main));
    let br = Bracket::open();
    let got = catch_unwind(AssertUnwindSafe(|| match which { 0 => topo::union(a, b, tol), 1 => topo::intersect(a, b, tol), _ => topo::subtract(a, b, tol) }));
    let log = br.finish();
    R11260_AS_MAIN.with(|m| m.set(false));
    let log = (log.verdicts.iter().map(|v| format!("{:?}{:?}", v.predicate, v.sign)).collect(), log.escalations.iter().map(|e| format!("{:?}", e.source.predicate)).collect());
    let (what, ok) = match got {
        Ok(Ok(r)) => (vol(&r), true),
        Ok(Err(e)) => (format!("refused {}", format!("{e:?}").chars().take(160).collect::<String>()), false),
        Err(_) => ("PANIC".into(), false),
    };
    Said { what, ok, log }
}

fn volume(r: &BooleanResult<f64>) -> String {
    match r.body() {
        None => "empty".into(),
        Some(b) => {
            let v = topo::mass_properties(&b.body, Tol::witness(), topo::test_support::resolution(1e-6));
            format!("{:?} faces {}", v.map(|m| (m.enclosure.volume * 1e6).round() / 1e6).map_err(|_| ()), b.body.faces().count())
        }
    }
}

fn poses() {
    let (seed, secs) = (arg(2) as u64, arg(3));
    let start = std::time::Instant::now();
    let mut r = Rng::from_seed(seed);
    let tol = Tol::witness();
    let eps = tol.eps();
    let (mut n, mut both_ok, mut lost, mut gained, mut turned) = (0, 0, 0, 0, 0);
    let (mut boxes, mut cm, mut ch, mut closed_lost, mut closed_won, mut parted, mut member_f64) = (0, 0, 0, 0, 0, 0, 0);
    while start.elapsed().as_secs_f64() < secs {
        n += 1;
        let g = [-1.0, -0.5, 0.0, 0.5, 1.0];
        let near = |r: &mut Rng| match r.below(6) { 0 => eps * r.range(-20., 20.), 1 => r.log_uniform(1e-7, 1e-2) * [1., -1.][r.below(2)], _ => 0.0 };
        let mut draw = |r: &mut Rng, kinds: &[usize]| Shape {
            kind: kinds[r.below(kinds.len())], turn: r.below(12),
            at: [0, 1, 2].map(|_| g[r.below(5)] + if r.below(3) == 0 { near(r) } else { 0.0 }),
            size: [[0.5, 1.0, 1.5][r.below(3)], [0.5, 1.0, 2.0][r.below(3)], [0.5, 1.0, 2.0][r.below(3)]],
        };
        let mut a = draw(&mut r, &[0, 1, 2, 3, 5]);
        a.at = [0.0; 3]; a.turn = 0;
        let b = draw(&mut r, &[1, 2, 3, 4, 4, 4]);
        let which = r.below(3);
        let moved = r.below(4);
        let build = |p: f64| catch_unwind(AssertUnwindSafe(|| (
            finished("a", shape::<f64>(a, p, (moved == 3).then_some(3), tol), tol),
            finished("b", shape::<f64>(b, p, (moved < 3).then_some(moved), tol), tol))));
        let Ok((fa, fb)) = build(0.0) else { continue };
        let old = op::<f64>(which, &fa, &fb, tol, true, volume);
        let new = op::<f64>(which, &fa, &fb, tol, false, volume);
        match (old.ok, new.ok) {
            (true, true) if old.what == new.what => both_ok += 1,
            (true, true) => { turned += 1; println!("TURNED {} / {} op {which} {a:?} {b:?}", old.what, new.what) }
            (true, false) => { lost += 1; println!("LOST {} / {} op {which} {a:?} {b:?}", old.what, new.what) }
            (false, true) => { gained += 1; println!("GAINED {} / {} op {which}", old.what, new.what) }
            _ => {}
        }
        if (!new.ok && !old.ok) || std::env::args().nth(4).is_some() { continue }
        // Over a box.
        let half = r.log_uniform(1e-7, 1e-4);
        let over = |main: bool, half: f64| {
            let budget = SymBudget { max_terms: 4096, max_degree: 128 };
            catch_unwind(AssertUnwindSafe(|| with_session(budget, || {
                let p = Sym::param_over(ParamSymbol::new(test_utils::symbol_id("p")), Interval::from_bounds(-half, half), -half, half);
                let fa = finished("a", shape::<Boxed>(a, p, (moved == 3).then_some(3), tol), tol);
                let fb = finished("b", shape::<Boxed>(b, p, (moved < 3).then_some(moved), tol), tol);
                op::<Boxed>(which, &fa, &fb, tol, main, |r| if r.body().is_some() { "body".into() } else { "empty".into() })
            }).0))
        };
        let (Ok(bm), Ok(bh)) = (over(true, half), over(false, half)) else { continue };
        boxes += 1;
        let shut = |s: &Said| s.ok && s.log.1.is_empty();
        cm += usize::from(shut(&bm)); ch += usize::from(shut(&bh));
        let clear = |s: &Said| s.log.1.iter().filter(|p| p.contains("EdgeFacePose::Clearance")).count();
        if clear(&bh) != clear(&bm) {
            println!("clearances left open {} main, {} head; ok {} {}; half {half:e} moved {moved} op {which} {a:?} {b:?}: main open {:?}", clear(&bm), clear(&bh), bm.ok, bh.ok, bm.log.1.iter().take(12).collect::<Vec<_>>());
            for k in 1..7 {
                let h = half * 0.3f64.powi(k);
                let (Ok(m), Ok(d)) = (over(true, h), over(false, h)) else { break };
                println!("   at {h:.1e}: main ok {} open {}; head ok {} open {} of them clearances {}{}", m.ok, m.log.1.len(), d.ok, d.log.1.len(), clear(&d), if shut(&m) && !shut(&d) { "  <<< closed on main alone" } else { "" });
                if shut(&m) && shut(&d) { break }
            }
        }
        if shut(&bm) && !shut(&bh) { closed_lost += 1; println!("BOX CLOSED ON MAIN, OPEN ON HEAD half {half:e} moved {moved} op {which} {a:?} {b:?}: {} {:?}", bh.what, bh.log.1) }
        if !shut(&bm) && shut(&bh) { closed_won += 1 }
        if shut(&bh) {
            for x in [0.0, 1.0, -1.0, 0.37] {
                let Ok((fa, fb)) = build(half * x) else { continue };
                let m = op::<f64>(which, &fa, &fb, tol, false, volume);
                member_f64 += 1;
                if m.log != bh.log || !m.ok {
                    parted += 1;
                    if parted < 6 {
                        let at = m.log.0.iter().zip(&bh.log.0).position(|(x, y)| x != y);
                        let mo = op::<f64>(which, &fa, &fb, tol, true, volume);
                        println!("PARTED member {x} half {half:e} moved {moved} op {which} {a:?} {b:?}: {} at {at:?} {:?} {:?} open {:?}; on main alike {}", m.what, at.map(|i| &m.log.0[i]), at.map(|i| &bh.log.0[i]), m.log.1, mo.log == bm.log);
                    }
                }
            }
        }
    }
    println!("seed {seed}: pairs {n}: both answer alike {both_ok}, lost {lost}, gained {gained}, turned {turned}");
    println!("boxes {boxes}: closed main {cm} head {ch}, lost {closed_lost}, won {closed_won}; members {member_f64}, parted {parted}");
}

/// A rod with a flat that leans off its axis by `lean`, whose edges are arcs of
/// an ellipse `1/lean` long, and a block over its cap whose face is `deep` under it.
fn leaning() {
    let tol = Tol::witness();
    let (seed, secs) = (arg(2) as u64, arg(3));
    let start = std::time::Instant::now();
    let mut r = Rng::from_seed(seed);
    let mut tally = std::collections::BTreeMap::new();
    let pt = |x: f64, y: f64, b: f64| (Point2::new(x, y), b);
    while start.elapsed().as_secs_f64() < secs {
        let lean = r.log_uniform(arg(4), arg(5));
        let x = r.range(-0.7, 0.7);
        let deep = [0.0, r.log_uniform(1.1e-8, 1e-6), -r.log_uniform(1.1e-8, 1e-6), 0.3][r.below(4)];
        let rod = finished("rod", prism_at::<f64>(vec![pt(1., 0., 1.), pt(-1., 0., 1.)], 0.0, 1.0, tol), tol);
        let cut = prism_at::<f64>(vec![pt(x, -3., 0.), pt(4., -3., 0.), pt(4., 3., 0.), pt(x, 3., 0.)], -1.0, 3.0, tol);
        let turn = geom_core::test_support::rigid(&Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), lean), tol);
        let cut = finished("cut", topo::transform_rigid(&cut, &turn).unwrap(), tol);
        let flat = match topo::subtract(&rod, &cut, tol) { Ok(BooleanResult::Body(flat)) => flat, other => { *tally.entry(format!("no flat 1e{} {}", lean.log10().floor(), format!("{:?}", other.err()).chars().rev().take(150).collect::<String>().chars().rev().collect::<String>())).or_insert(0) += 1; continue } };
        let long = flat.body.edges().filter_map(|(_, e)| match flat.body.get_curve_geom(e.curve)?.certified()?.carrier() { geom::Curve3::Ellipse(e) => Some(geom::Conic::semi_axes(e).0), _ => None }).fold(0.0, f64::max);
        let (cx, cy) = (r.range(-0.5, 0.5), r.range(-0.5, 0.5));
        let blk = finished("block", prism_at::<f64>(vec![pt(cx - 2., cy - 2., 0.), pt(cx + 2., cy - 2., 0.), pt(cx + 2., cy + 2., 0.), pt(cx - 2., cy + 2., 0.)], 1.0 - deep, 1.0, tol), tol);
        let which = r.below(3);
        let old = op::<f64>(which, &flat.body, &blk, tol, true, volume);
        let new = op::<f64>(which, &flat.body, &blk, tol, false, volume);
        let kind = match (old.ok, new.ok) { (true, true) if old.what == new.what => "alike", (true, true) => "TURNED", (true, false) => "LOST", (false, true) => "GAINED", _ => "both refuse" };
        if kind.chars().next().unwrap().is_uppercase() { println!("{kind} lean {lean:e} x {x} deep {deep:e} op {which} long {long:e}: {} / {}", old.what, new.what); }
        *tally.entry(format!("{kind} long 1e{}", long.log10().floor())).or_insert(0) += 1;
    }
    println!("{tally:#?}");
}
/// A cap of a disc or of a ball, its size boxed, resting on a face whose plane
/// holds the cap's chord: the cap's arcs end on the face at every member.
fn caps<T: topo::AtRestPolicy + geom_core::Decide>(kind: usize, h: T, bulge: f64, tol: Tol) -> (T::Finished, T::Finished) {
    let k = T::from_f64;
    let (z, o) = (T::zero(), T::one());
    let pt = |x: T, y: T, b: f64| (Point2::new(x, y), k(b));
    let cap = match kind {
        // A disc's cap on the plane y = 0, its half chord h.
        0 => prism_at(vec![pt(h, z, bulge), pt(-h, z, 0.)], z, o, tol),
        // The same on the plane y = h.
        1 => prism_at(vec![pt(h, h, bulge), pt(-h, h, 0.)], z, o, tol),
        // A quarter disc's worth, one side upright.
        2 => prism_at(vec![pt(z, h, 0.), pt(h, h, bulge), pt(z, h + h, 0.)], z, o, tol),
        // A dome, turned whole and in part.
        3 => revolved_about_y_at(vec![pt(z, h, 0.), pt(h, h, bulge / 2.4), pt(z, h + h * k(0.5), 0.)], Revolution::Full, tol),
        _ => revolved_about_y_at(vec![pt(z, h, 0.), pt(h, h, bulge / 2.4), pt(z, h + h * k(0.5), 0.)], Revolution::Partial(k(2.0)), tol),
    };
    let top = if kind == 0 { z } else { h };
    let (m, w) = (k(-3.0), k(3.0));
    let block = topo::transform_rigid(&prism_at(vec![pt(m, m, 0.), pt(w, m, 0.), pt(w, top, 0.), pt(m, top, 0.)], z, k(6.0), tol),
        &RigidMotion::translation(Vec3::new(z, z, m)).unwrap()).unwrap();
    (finished("cap", cap, tol), finished("block", block, tol))
}

fn rest() {
    let tol = Tol::witness();
    let half = 1e-6;
    let only = arg(2) as usize;
    for (at, bulge) in [(0.75, 0.3), (1.0, (std::f64::consts::PI / 8.0).tan()), (0.7, 0.8)] {
        for which in 0..3 {
            let (a, b) = caps::<f64>(only, at, bulge, tol);
            let m = [true, false].map(|main| op::<f64>(which, &a, &b, tol, main, volume));
            let x = [true, false].map(|main| with_session(SymBudget { max_terms: 4096, max_degree: 128 }, || {
                let p = Sym::param_over(ParamSymbol::new(test_utils::symbol_id("p")), Interval::from_bounds(at - half, at + half), at - half, at + half);
                let (a, b) = caps::<Boxed>(only, p, bulge, tol);
                op::<Boxed>(which, &a, &b, tol, main, |r| if r.body().is_some() { "body".into() } else { "empty".into() })
            }).0);
            println!("cap {only} at {at} bulge {bulge:.3} op {which}: f64 {} | {}; member's open {} | {}; box main {} open {:?} | head {} open {:?}; records alike with member main {} head {}",
                m[0].what, m[1].what, m[0].log.1.len(), m[1].log.1.len(), x[0].what, x[0].log.1, x[1].what, x[1].log.1, x[0].log == m[0].log, x[1].log == m[1].log);
        }
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    match std::env::args().nth(1).as_deref() { Some("poses") => poses(), Some("rest") => rest(), Some("lean") => leaning(), _ => panic!("poses | lean") }
}
